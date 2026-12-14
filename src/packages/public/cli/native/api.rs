use std::collections::HashSet;
use std::io::{Read, Write};

use clap::{Arg, ArgAction, ArgMatches, Command};
use fern_cli_sdk::error::CliError;
use fern_cli_sdk::formatter::OutputPipeline;
use fern_cli_sdk::openapi::AppContext;
use fern_cli_sdk::profiles::selection::outranks_env;
use fern_cli_sdk::sdk_executor::{block_on, SdkError, SdkRequestExecutor};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, ACCEPT, CONTENT_TYPE};
use reqwest::{Method, Url};
use serde_json::{json, Map, Value};

const WORKSPACE_PLACEHOLDERS: [&str; 2] = ["{workspace}", "{workspaceSlug}"];

pub fn command() -> Command {
    Command::new("api")
        .about("Make an authenticated request to any Interfere API path")
        .long_about(
            "Make an authenticated request to any Interfere API path, with the same sign-in, \
             keys and profiles as every other command. Fields become a JSON body, or query \
             parameters for GET and HEAD requests and when --input supplies the body.",
        )
        .arg(
            Arg::new("method")
                .required(true)
                .value_name("METHOD")
                .help("HTTP method, such as GET, POST, PATCH or DELETE"),
        )
        .arg(
            Arg::new("path")
                .required(true)
                .value_name("PATH")
                .help(
                    "API path starting with /, such as /v3/workspaces/{workspace}/queries/problems.list. \
                     {workspace} and {workspaceSlug} are replaced with the workspace slug",
                ),
        )
        .arg(
            Arg::new("raw-field")
                .short('f')
                .long("raw-field")
                .value_name("KEY=VALUE")
                .action(ArgAction::Append)
                .help("Add a string field. Nest with brackets: args[problemId]=PRB-1; append with []: tags[]=a"),
        )
        .arg(
            Arg::new("field")
                .short('F')
                .long("field")
                .value_name("KEY=VALUE")
                .action(ArgAction::Append)
                .help(
                    "Add a typed field: true, false, null and integers become JSON values, \
                     @FILE reads the value from a file and @- from standard input",
                ),
        )
        .arg(
            Arg::new("input")
                .long("input")
                .value_name("FILE")
                .help("Send the file as the request body; - reads standard input"),
        )
        .arg(
            Arg::new("header")
                .short('H')
                .long("header")
                .value_name("NAME: VALUE")
                .action(ArgAction::Append)
                .help("Add a request header"),
        )
        .arg(
            Arg::new("paginate")
                .long("paginate")
                .action(ArgAction::SetTrue)
                .help("Request each following page while the response returns a cursor, and print every page"),
        )
        .arg(
            Arg::new("include")
                .short('i')
                .long("include")
                .action(ArgAction::SetTrue)
                .help("Print the HTTP status line and response headers before the body"),
        )
        .arg(
            Arg::new("workspace")
                .long("workspace")
                .value_name("SLUG")
                .help("Workspace slug for {workspace}; defaults to INTERFERE_WORKSPACE or the profile's workspace"),
        )
        .after_help(
            "Examples:\n  \
             interfere api GET /v3/workspaces\n  \
             interfere api POST /v3/workspaces/{workspace}/queries/problems.getById -f 'args[problemId]=PRB-1'\n  \
             interfere api GET /v3/findings/FINDING_ID/traces -F limit=50 --paginate --query 'traces[*].traceId'",
        )
}

pub fn run(matches: &ArgMatches, ctx: &AppContext) -> Result<(), CliError> {
    let method = request_method(matches)?;
    let path = request_path(matches)?;
    let fields = fields(matches)?;
    let headers = request_headers(matches)?;
    let input = matches
        .get_one::<String>("input")
        .map(|file| read_source(file))
        .transpose()?;
    let fields_in_query = input.is_some() || method == Method::GET || method == Method::HEAD;
    let query: Vec<(String, String)> = if fields_in_query {
        fields
            .iter()
            .map(|(key, value)| (key.clone(), text(value)))
            .collect()
    } else {
        Vec::new()
    };
    let body = match input {
        Some(bytes) => Some(bytes),
        None if fields_in_query || fields.is_empty() => None,
        None => Some(json_body(&fields)?.to_string().into_bytes()),
    };

    if dry_run(matches) {
        let display = format!("{}{}", ctx.effective_base_url().trim_end_matches('/'), path);
        let url = with_query(parse_url(&display, &display)?, &query, &[]);
        let plan = json!({
            "dryRun": true,
            "method": method.as_str(),
            "url": url.as_str(),
            "headers": headers
                .iter()
                .map(|(name, value)| json!([name.as_str(), value.to_str().unwrap_or_default()]))
                .collect::<Vec<_>>(),
            "body": body.as_deref().map(body_preview),
        });
        return pipeline(matches)?
            .emit(&mut std::io::stdout().lock(), &plan, false, true)
            .map_err(|error| CliError::Other(error.into()));
    }

    let base = request_base(ctx)?;
    let output = pipeline(matches)?;
    let include = matches.get_flag("include");
    let paginate = matches.get_flag("paginate");
    let executor = ctx.build_sdk_executor();
    let mut cursor: Vec<(String, String)> = Vec::new();
    let mut seen = HashSet::new();
    loop {
        let url = with_query(parse_url(&format!("{base}{path}"), &base)?, &query, &cursor);
        let mut request = reqwest::Request::new(method.clone(), url);
        *request.headers_mut() = header_map(&headers, body.is_some());
        if let Some(bytes) = &body {
            *request.body_mut() = Some(reqwest::Body::from(bytes.clone()));
        }
        let response = block_on(executor.execute(request))?;
        let status = response.status();
        let head = include.then(|| {
            let mut head = format!(
                "{:?} {} {}\n",
                response.version(),
                status.as_u16(),
                status.canonical_reason().unwrap_or_default()
            );
            for (name, value) in response.headers() {
                head.push_str(&format!(
                    "{}: {}\n",
                    name,
                    String::from_utf8_lossy(value.as_bytes())
                ));
            }
            head
        });
        let bytes = block_on(response.bytes())?;
        let mut stdout = std::io::stdout().lock();
        if let Some(head) = head {
            if !output.quiet {
                writeln!(stdout, "{head}").map_err(|error| CliError::Other(error.into()))?;
            }
        }
        if !status.is_success() {
            return Err(SdkError::Http {
                status: status.as_u16(),
                body: String::from_utf8_lossy(&bytes).into_owned(),
            }
            .into_cli_error());
        }
        let value = print_body(&output, &mut stdout, &bytes)?;
        if !paginate {
            return Ok(());
        }
        match next_cursor(value.as_ref(), &method, path_only(&path))? {
            None => return Ok(()),
            Some(next) => {
                if !seen.insert(next.clone()) {
                    return Err(CliError::Validation(
                        "--paginate stopped: the API returned the same cursor twice.".into(),
                    ));
                }
                cursor = next;
            }
        }
    }
}

fn dry_run(matches: &ArgMatches) -> bool {
    matches
        .try_get_one::<bool>("dry-run")
        .ok()
        .flatten()
        .copied()
        .unwrap_or(false)
}

fn pipeline(matches: &ArgMatches) -> Result<OutputPipeline, CliError> {
    OutputPipeline::from_matches(matches, "interfere")
        .map_err(|error| CliError::Validation(error.to_string()))
}

fn request_method(matches: &ArgMatches) -> Result<Method, CliError> {
    let raw = matches
        .get_one::<String>("method")
        .ok_or_else(|| CliError::Validation("Pass an HTTP method, such as GET.".into()))?;
    Method::from_bytes(raw.to_ascii_uppercase().as_bytes())
        .map_err(|_| CliError::Validation(format!("Unknown HTTP method: {raw}")))
}

fn workspace(matches: &ArgMatches) -> Option<String> {
    let environment = || std::env::var("INTERFERE_WORKSPACE").ok();
    let profile = || fern_cli_sdk::profiles::parameter_default("workspaceSlug", "workspace");
    matches
        .get_one::<String>("workspace")
        .cloned()
        .or_else(|| {
            if outranks_env() {
                profile().or_else(environment)
            } else {
                environment().or_else(profile)
            }
        })
        .map(|slug| slug.trim().to_string())
        .filter(|slug| !slug.is_empty())
}

fn request_path(matches: &ArgMatches) -> Result<String, CliError> {
    let raw = matches
        .get_one::<String>("path")
        .ok_or_else(|| CliError::Validation("Pass an API path, such as /v3/workspaces.".into()))?;
    if !raw.starts_with('/') || raw.starts_with("//") {
        return Err(CliError::Validation(
            "Pass an API path that starts with /, such as /v3/workspaces. Full URLs are refused so \
             your credentials are only sent to the Interfere API; use --base-url to change the host."
                .into(),
        ));
    }
    if !WORKSPACE_PLACEHOLDERS
        .iter()
        .any(|placeholder| raw.contains(placeholder))
    {
        return Ok(raw.clone());
    }
    let slug = workspace(matches).ok_or_else(|| {
        CliError::Validation(
            "The path uses {workspace}: pass --workspace <slug> or set INTERFERE_WORKSPACE.".into(),
        )
    })?;
    if slug.contains(['/', '?', '#', '%']) {
        return Err(CliError::Validation(format!(
            "Invalid workspace slug: {slug}"
        )));
    }
    Ok(WORKSPACE_PLACEHOLDERS
        .iter()
        .fold(raw.clone(), |path, placeholder| {
            path.replace(placeholder, &slug)
        }))
}

fn path_only(path: &str) -> &str {
    path.split(['?', '#']).next().unwrap_or(path)
}

pub fn request_base(ctx: &AppContext) -> Result<String, CliError> {
    match ctx.base_url_override() {
        Some(override_url) => {
            let url = Url::parse(override_url)
                .map_err(|error| CliError::Validation(format!("Invalid --base-url: {error}")))?;
            Ok(url.origin().ascii_serialization())
        }
        None => Ok(ctx.effective_base_url().trim_end_matches('/').to_string()),
    }
}

fn parse_url(raw: &str, base: &str) -> Result<Url, CliError> {
    let url = Url::parse(raw)
        .map_err(|error| CliError::Validation(format!("Invalid API path: {error}")))?;
    let expected = Url::parse(base)
        .map_err(|error| CliError::Validation(format!("Invalid API base URL: {error}")))?;
    if url.origin() != expected.origin() {
        return Err(CliError::Validation(
            "The API path must stay on the Interfere API host.".into(),
        ));
    }
    Ok(url)
}

fn with_query(mut url: Url, query: &[(String, String)], cursor: &[(String, String)]) -> Url {
    let replaced: HashSet<&str> = cursor.iter().map(|(name, _)| name.as_str()).collect();
    let pairs: Vec<&(String, String)> = query
        .iter()
        .filter(|(name, _)| !replaced.contains(name.as_str()))
        .chain(cursor.iter())
        .collect();
    if !pairs.is_empty() {
        let mut serializer = url.query_pairs_mut();
        for (name, value) in pairs {
            serializer.append_pair(name, value);
        }
    }
    url
}

fn read_source(file: &str) -> Result<Vec<u8>, CliError> {
    if file == "-" {
        let mut bytes = Vec::new();
        std::io::stdin().read_to_end(&mut bytes).map_err(|error| {
            CliError::Validation(format!("Cannot read standard input: {error}"))
        })?;
        return Ok(bytes);
    }
    std::fs::read(file)
        .map_err(|error| CliError::Validation(format!("Cannot read {file}: {error}")))
}

fn fields(matches: &ArgMatches) -> Result<Vec<(String, Value)>, CliError> {
    let mut indexed: Vec<(usize, String, Value)> = Vec::new();
    for (id, typed) in [("raw-field", false), ("field", true)] {
        let (Some(values), Some(indices)) =
            (matches.get_many::<String>(id), matches.indices_of(id))
        else {
            continue;
        };
        for (index, entry) in indices.zip(values) {
            let (key, raw) = entry.split_once('=').ok_or_else(|| {
                CliError::Validation(format!("Fields take KEY=VALUE, got: {entry}"))
            })?;
            let value = if typed {
                typed_value(raw)?
            } else {
                Value::String(raw.to_string())
            };
            indexed.push((index, key.to_string(), value));
        }
    }
    indexed.sort_by_key(|(index, _, _)| *index);
    Ok(indexed
        .into_iter()
        .map(|(_, key, value)| (key, value))
        .collect())
}

fn typed_value(raw: &str) -> Result<Value, CliError> {
    Ok(match raw {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        "null" => Value::Null,
        _ => {
            if let Ok(number) = raw.parse::<i64>() {
                json!(number)
            } else if let Some(file) = raw.strip_prefix('@') {
                Value::String(String::from_utf8_lossy(&read_source(file)?).into_owned())
            } else {
                Value::String(raw.to_string())
            }
        }
    })
}

fn key_path(key: &str) -> Result<Vec<String>, CliError> {
    let invalid = || CliError::Validation(format!("Invalid field name: {key}"));
    let (head, mut rest) = match key.find('[') {
        Some(index) => key.split_at(index),
        None => (key, ""),
    };
    if head.is_empty() {
        return Err(invalid());
    }
    let mut parts = vec![head.to_string()];
    while !rest.is_empty() {
        let close = rest
            .find(']')
            .filter(|_| rest.starts_with('['))
            .ok_or_else(invalid)?;
        parts.push(rest[1..close].to_string());
        rest = &rest[close + 1..];
    }
    Ok(parts)
}

fn insert(target: &mut Value, parts: &[String], value: Value, key: &str) -> Result<(), CliError> {
    let conflict = || CliError::Validation(format!("Field {key} conflicts with another field"));
    let Some((first, rest)) = parts.split_first() else {
        *target = value;
        return Ok(());
    };
    if first.is_empty() {
        if target.is_null() {
            *target = Value::Array(Vec::new());
        }
        let array = target.as_array_mut().ok_or_else(conflict)?;
        let mut element = Value::Null;
        insert(&mut element, rest, value, key)?;
        array.push(element);
        return Ok(());
    }
    if target.is_null() {
        *target = Value::Object(Map::new());
    }
    let object = target.as_object_mut().ok_or_else(conflict)?;
    let slot = object.entry(first.clone()).or_insert(Value::Null);
    insert(slot, rest, value, key)
}

fn json_body(fields: &[(String, Value)]) -> Result<Value, CliError> {
    let mut body = Value::Object(Map::new());
    for (key, value) in fields {
        insert(&mut body, &key_path(key)?, value.clone(), key)?;
    }
    Ok(body)
}

fn text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

fn request_headers(matches: &ArgMatches) -> Result<Vec<(HeaderName, HeaderValue)>, CliError> {
    matches
        .get_many::<String>("header")
        .into_iter()
        .flatten()
        .map(|entry| {
            let invalid =
                || CliError::Validation(format!("Headers take 'Name: value', got: {entry}"));
            let (name, value) = entry.split_once(':').ok_or_else(invalid)?;
            Ok((
                HeaderName::from_bytes(name.trim().as_bytes()).map_err(|_| invalid())?,
                HeaderValue::from_str(value.trim()).map_err(|_| invalid())?,
            ))
        })
        .collect()
}

fn header_map(headers: &[(HeaderName, HeaderValue)], has_body: bool) -> HeaderMap {
    let mut map = HeaderMap::new();
    for (name, value) in headers {
        map.append(name.clone(), value.clone());
    }
    if !map.contains_key(ACCEPT) {
        map.insert(ACCEPT, HeaderValue::from_static("application/json"));
    }
    if has_body && !map.contains_key(CONTENT_TYPE) {
        map.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    }
    map
}

fn body_preview(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes)
        .unwrap_or_else(|_| Value::String(String::from_utf8_lossy(bytes).into_owned()))
}

fn print_body(
    output: &OutputPipeline,
    stdout: &mut impl Write,
    bytes: &[u8],
) -> Result<Option<Value>, CliError> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let parsed = serde_json::from_slice::<Value>(bytes).ok();
    match &parsed {
        Some(value) if !output.is_raw() => output
            .emit(stdout, value, false, true)
            .map_err(|error| CliError::Other(error.into()))?,
        _ if output.quiet => {}
        _ => {
            stdout
                .write_all(bytes)
                .and_then(|()| writeln!(stdout))
                .map_err(|error| CliError::Other(error.into()))?;
        }
    }
    Ok(parsed)
}

fn next_cursor(
    value: Option<&Value>,
    method: &Method,
    path: &str,
) -> Result<Option<Vec<(String, String)>>, CliError> {
    let Some(page) = value.and_then(Value::as_object) else {
        return Ok(None);
    };
    if page.get("hasMore") == Some(&Value::Bool(false)) {
        return Ok(None);
    }
    match page.get("cursor").or_else(|| page.get("nextCursor")) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(fields)) => Ok(Some(
            fields
                .iter()
                .filter(|(_, field)| !field.is_null())
                .map(|(name, field)| (name.clone(), text(field)))
                .collect(),
        )),
        Some(scalar) => {
            let name = cursor_parameter(method, path)?;
            Ok(Some(vec![(name, text(scalar))]))
        }
    }
}

fn cursor_parameter(method: &Method, path: &str) -> Result<String, CliError> {
    let undeclared = || {
        CliError::Validation(format!(
            "--paginate cannot continue: {method} {path} returned a cursor, but the API declares no \
             cursor parameter for it."
        ))
    };
    let spec: Value = serde_json::from_str(crate::SPECIFICATION)
        .map_err(|error| CliError::Other(error.into()))?;
    let paths = spec["paths"].as_object().ok_or_else(undeclared)?;
    let method_key = method.as_str().to_ascii_lowercase();
    let (_, item) = paths
        .iter()
        .find(|(template, item)| {
            item.get(&method_key).is_some() && template_matches(template, path)
        })
        .ok_or_else(undeclared)?;
    let names: Vec<&str> = [&item["parameters"], &item[&method_key]["parameters"]]
        .into_iter()
        .filter_map(Value::as_array)
        .flatten()
        .filter(|parameter| parameter["in"] == "query")
        .filter_map(|parameter| parameter["name"].as_str())
        .collect();
    ["cursor", "after"]
        .into_iter()
        .find(|name| names.contains(name))
        .map(str::to_string)
        .ok_or_else(undeclared)
}

fn template_matches(template: &str, path: &str) -> bool {
    let expected: Vec<&str> = template.split('/').collect();
    let actual: Vec<&str> = path.split('/').collect();
    expected.len() == actual.len()
        && expected.iter().zip(&actual).all(|(segment, value)| {
            if segment.starts_with('{') && segment.ends_with('}') {
                !value.is_empty()
            } else {
                segment == value
            }
        })
}
