use std::collections::HashSet;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use clap::{Arg, ArgAction, ArgMatches, Command};
use fern_cli_sdk::error::CliError;
use fern_cli_sdk::openapi::AppContext;
use reqwest::header::CONTENT_TYPE;
use reqwest::Method;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::release::{self, Client, Target};

const CHUNK_EXTENSIONS: [&str; 3] = ["js", "mjs", "cjs"];
const BUNDLERS: [&str; 5] = ["webpack", "turbopack", "rollup", "rolldown", "tsc"];
const SPEC_DEBUG_ID: &str = "//# debugId=";
const CHUNK_BYTES: usize = 8 * 1024 * 1024;
const LEGACY_CHUNK_BYTES: usize = 512 * 1024;
const BATCH_MAX_BODY_BYTES: u64 = 512 * 1024;
const BATCH_MAX_FILES: u64 = 32;
const RETRIES: u32 = 4;

pub fn command() -> Command {
    Command::new("sourcemaps")
        .about("Publish source maps for a release")
        .subcommand_required(true)
        .arg_required_else_help(true)
        .subcommand(
            release::release_args(
                Command::new("upload")
                    .about("Publish the source maps under build output folders to a commit's release")
                    .long_about(
                        "Find every .js, .mjs and .cjs file with a sibling .map file under each \
                         folder and publish the maps to the commit's release, registering the \
                         release first. Upload paths are relative to each folder's parent, so \
                         .next/static uploads as static/chunks/... Files on disk are never \
                         changed. Reads the workspace secret from INTERFERE_SECRET_KEY or \
                         INTERFERE_API_KEY.",
                    )
                    .after_help(
                        "Example:\n  \
                         interfere sourcemaps upload --commit \"$GITHUB_SHA\" --service checkout-web \
                         --environment production .next/static .next/server",
                    ),
            )
            .arg(
                Arg::new("bundler")
                    .long("bundler")
                    .value_name("NAME")
                    .value_parser(BUNDLERS)
                    .default_value("webpack")
                    .help("Bundler that produced the maps"),
            )
            .arg(
                Arg::new("dirs")
                    .value_name("DIR")
                    .required(true)
                    .action(ArgAction::Append)
                    .help("Build output folder to search, such as .next/static"),
            ),
        )
}

pub fn run(matches: &ArgMatches, ctx: &AppContext) -> Result<(), CliError> {
    match matches.subcommand() {
        Some(("upload", upload)) => release::report(publish(upload, ctx)),
        _ => Err(CliError::Validation(
            "Run interfere sourcemaps upload --help for usage.".into(),
        )),
    }
}

struct SourceMap {
    path: String,
    chunk_url: String,
    content: Vec<u8>,
    hash: String,
    debug_id: String,
}

fn publish(matches: &ArgMatches, ctx: &AppContext) -> Result<(), CliError> {
    let target = Target::from_matches(matches)?;
    let bundler = matches
        .get_one::<String>("bundler")
        .cloned()
        .unwrap_or_else(|| "webpack".into());
    let dirs: Vec<PathBuf> = matches
        .get_many::<String>("dirs")
        .into_iter()
        .flatten()
        .map(PathBuf::from)
        .collect();
    let files = discover(&dirs)?;
    if release::dry_run(matches) {
        return release::print_json(&json!({
            "dryRun": true,
            "release": target.slug(),
            "bundler": bundler,
            "files": files
                .iter()
                .map(|file| json!({
                    "path": file.path,
                    "chunkUrl": file.chunk_url,
                    "debugId": file.debug_id,
                    "sizeBytes": file.content.len(),
                }))
                .collect::<Vec<_>>(),
        }));
    }
    let client = Client::new(
        ctx,
        release::workspace_secret(&release::read_env)?,
        &target.service,
    )?;
    let (slug, stored) = release::run_async(upload(&client, &target, &bundler, &files))?;
    eprintln!(
        "Published {} source maps to release {slug}; {stored} were already stored.",
        files.len()
    );
    Ok(())
}

fn discover(dirs: &[PathBuf]) -> Result<Vec<SourceMap>, CliError> {
    let mut files = Vec::new();
    for dir in dirs {
        let root = dir.canonicalize().map_err(|error| {
            CliError::Validation(format!("Cannot read {}: {error}", dir.display()))
        })?;
        if !root.is_dir() {
            return Err(CliError::Validation(format!(
                "{} is not a folder.",
                dir.display()
            )));
        }
        let base = root.parent().unwrap_or(&root).to_path_buf();
        let mut chunks = Vec::new();
        walk(&root, &mut chunks)?;
        for chunk in chunks {
            let mut map = chunk.clone().into_os_string();
            map.push(".map");
            let map = PathBuf::from(map);
            if !map.is_file() {
                continue;
            }
            let read = |file: &Path| {
                std::fs::read(file).map_err(|error| {
                    CliError::Validation(format!("Cannot read {}: {error}", file.display()))
                })
            };
            let content = read(&map)?;
            let path = public_path(&base, &map);
            let chunk_debug_id = read_debug_id_from_js(&String::from_utf8_lossy(&read(&chunk)?));
            files.push(SourceMap {
                debug_id: debug_id(&path, chunk_debug_id, &content),
                hash: hex(&Sha256::digest(&content)),
                chunk_url: public_path(&base, &chunk),
                path,
                content,
            });
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    if let Some(pair) = files.windows(2).find(|pair| pair[0].path == pair[1].path) {
        return Err(CliError::Validation(format!(
            "Two folders produce the same upload path {}; pass folders with different names.",
            pair[0].path
        )));
    }
    if files.is_empty() {
        let searched: Vec<String> = dirs.iter().map(|dir| dir.display().to_string()).collect();
        return Err(CliError::Validation(format!(
            "No .js, .mjs or .cjs file with a sibling .map file under {}. Build with source maps \
             enabled and keep them until this upload.",
            searched.join(", ")
        )));
    }
    Ok(files)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), CliError> {
    let entries = std::fs::read_dir(dir)
        .map_err(|error| CliError::Validation(format!("Cannot read {}: {error}", dir.display())))?;
    for entry in entries {
        let entry = entry.map_err(|error| CliError::Other(error.into()))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|error| CliError::Other(error.into()))?;
        if kind.is_dir() {
            walk(&path, out)?;
        } else if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| CHUNK_EXTENSIONS.contains(&extension))
            && path.is_file()
        {
            out.push(path);
        }
    }
    Ok(())
}

fn public_path(base: &Path, file: &Path) -> String {
    file.strip_prefix(base)
        .unwrap_or(file)
        .components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn is_debug_id_char(character: char) -> bool {
    character.is_ascii_hexdigit() || character == '-'
}

pub fn read_debug_id_from_js(content: &str) -> Option<String> {
    content
        .rmatch_indices(SPEC_DEBUG_ID)
        .map(|(index, _)| {
            content[index + SPEC_DEBUG_ID.len()..]
                .chars()
                .take_while(|character| is_debug_id_char(*character))
                .collect::<String>()
        })
        .find(|id| !id.is_empty())
}

pub fn derived_debug_id(path: &str, content: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(path.as_bytes());
    hasher.update([0]);
    hasher.update(content);
    let digest = hex(&hasher.finalize());
    format!(
        "{}-{}-8{}-8{}-{}",
        &digest[0..8],
        &digest[8..12],
        &digest[13..16],
        &digest[17..20],
        &digest[20..32]
    )
}

pub fn debug_id(path: &str, chunk: Option<String>, content: &[u8]) -> String {
    chunk
        .or_else(|| {
            serde_json::from_slice::<Value>(content)
                .ok()?
                .get("debugId")?
                .as_str()
                .filter(|id| !id.is_empty() && id.chars().all(is_debug_id_char))
                .map(str::to_string)
        })
        .unwrap_or_else(|| derived_debug_id(path, content))
}

fn leaf_richness(map: &Value) -> [bool; 4] {
    let nonempty_array = |key: &str| {
        map.get(key)
            .and_then(Value::as_array)
            .is_some_and(|items| !items.is_empty())
    };
    let nonempty_text = |key: &str| {
        map.get(key)
            .and_then(Value::as_str)
            .is_some_and(|text| !text.is_empty())
    };
    [
        nonempty_array("sourcesContent"),
        nonempty_array("names"),
        nonempty_text("file"),
        nonempty_text("mappings"),
    ]
}

pub fn richness(content: &[u8]) -> Value {
    let flags = match serde_json::from_slice::<Value>(content) {
        Ok(map) if map.is_object() => match map.get("sections").and_then(Value::as_array) {
            None => leaf_richness(&map),
            Some(sections) => {
                let mut merged = [false, false, leaf_richness(&map)[2], false];
                for inner in sections
                    .iter()
                    .filter_map(|section| section.get("map"))
                    .filter(|inner| inner.is_object())
                {
                    let [contents, names, _, mappings] = leaf_richness(inner);
                    merged[0] |= contents;
                    merged[1] |= names;
                    merged[3] |= mappings;
                }
                merged
            }
        },
        _ => [false; 4],
    };
    json!({
        "hasSourcesContent": flags[0],
        "hasNames": flags[1],
        "hasFile": flags[2],
        "mappingsPresent": flags[3],
    })
}

#[derive(Debug, PartialEq)]
pub struct Capability {
    pub gzip: bool,
    pub max_body_bytes: u64,
    pub max_files: u64,
}

pub fn batch_capability(raw: Option<&Value>) -> Result<Option<Capability>, CliError> {
    let Some(raw) = raw else {
        return Ok(None);
    };
    let invalid =
        || CliError::Validation(format!("The API advertised an invalid batch upload: {raw}"));
    let fields = raw.as_object().ok_or_else(invalid)?;
    if fields.keys().any(|key| {
        !matches!(
            key.as_str(),
            "version" | "compression" | "maxBodyBytes" | "maxFiles"
        )
    }) || fields.get("version").and_then(Value::as_f64) != Some(1.0)
    {
        return Err(invalid());
    }
    let gzip = match fields.get("compression") {
        None => false,
        Some(value) if value == "gzip" => true,
        Some(_) => return Err(invalid()),
    };
    let bounded = |key: &str, max: u64| {
        fields
            .get(key)
            .and_then(Value::as_u64)
            .filter(|value| (1..=max).contains(value))
    };
    Ok(Some(Capability {
        gzip,
        max_body_bytes: bounded("maxBodyBytes", BATCH_MAX_BODY_BYTES).ok_or_else(invalid)?,
        max_files: bounded("maxFiles", BATCH_MAX_FILES).ok_or_else(invalid)?,
    }))
}

#[derive(Debug)]
pub enum Job {
    Single(usize),
    Batch(Vec<usize>),
}

fn batch_entry(path: &str, content: &[u8]) -> Value {
    json!({
        "path": path,
        "offset": 0,
        "bytes": base64::engine::general_purpose::STANDARD.encode(content),
    })
}

fn batch_body_len(entries: &[Value]) -> u64 {
    serde_json::to_vec(&json!({ "chunks": entries }))
        .map(|body| body.len() as u64)
        .unwrap_or(u64::MAX)
}

pub fn upload_jobs<P: AsRef<str>, C: AsRef<[u8]>>(
    files: &[(P, C)],
    capability: Option<&Capability>,
) -> Vec<Job> {
    let Some(limits) = capability else {
        return (0..files.len()).map(Job::Single).collect();
    };
    let mut jobs = Vec::new();
    let mut batch: Vec<usize> = Vec::new();
    let mut entries: Vec<Value> = Vec::new();
    for (index, (path, content)) in files.iter().enumerate() {
        let content = content.as_ref();
        let size = content.len() as u64;
        let entry = batch_entry(path.as_ref(), content);
        if size == 0
            || 4 * size.div_ceil(3) > limits.max_body_bytes
            || batch_body_len(std::slice::from_ref(&entry)) > limits.max_body_bytes
        {
            if !batch.is_empty() {
                jobs.push(Job::Batch(std::mem::take(&mut batch)));
                entries.clear();
            }
            jobs.push(Job::Single(index));
            continue;
        }
        entries.push(entry);
        if batch.len() as u64 >= limits.max_files
            || batch_body_len(&entries) > limits.max_body_bytes
        {
            let last = entries.pop();
            jobs.push(Job::Batch(std::mem::take(&mut batch)));
            entries = last.into_iter().collect();
        }
        batch.push(index);
    }
    if !batch.is_empty() {
        jobs.push(Job::Batch(batch));
    }
    jobs
}

fn gzip(bytes: &[u8]) -> Result<Vec<u8>, CliError> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder
        .write_all(bytes)
        .and_then(|()| encoder.finish())
        .map_err(|error| CliError::Other(error.into()))
}

fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default()
}

struct Session<'a> {
    client: &'a Client,
    slug: String,
    environment: Option<String>,
    expires_at: u64,
    grant: Option<String>,
    gzip: bool,
}

impl Session<'_> {
    fn remaining(&self) -> Result<Duration, CliError> {
        let now = now_seconds();
        if now >= self.expires_at {
            return Err(CliError::Validation(
                "Source-map upload session expired.".into(),
            ));
        }
        Ok(Duration::from_secs(self.expires_at - now))
    }

    fn query(&self) -> Vec<(&'static str, String)> {
        self.environment
            .iter()
            .map(|environment| ("environment", environment.clone()))
            .collect()
    }

    async fn put(
        &self,
        path: &str,
        query: &[(&str, String)],
        body: Vec<u8>,
        headers: &[(&str, String)],
    ) -> Result<(), CliError> {
        let compressed = if self.gzip { Some(gzip(&body)?) } else { None };
        let mut request = self
            .client
            .request(Method::PUT, path)
            .query(&self.query())
            .query(query)
            .timeout(self.remaining()?.min(Duration::from_secs(60)));
        for (name, value) in headers {
            request = request.header(*name, value);
        }
        if let Some(grant) = &self.grant {
            request = request.header("x-interfere-upload-grant", grant);
        }
        request = match compressed {
            Some(smaller) if smaller.len() < body.len() => {
                request.header("content-encoding", "gzip").body(smaller)
            }
            _ => request.body(body),
        };
        self.client.send(request, RETRIES).await.map(|_| ())
    }
}

async fn upload(
    client: &Client,
    target: &Target,
    bundler: &str,
    files: &[SourceMap],
) -> Result<(String, usize), CliError> {
    let release = client.register(target, RETRIES).await?;
    let slug = release.slug;
    let base = format!("/v3/releases/{slug}/source-maps");
    let environment_query: Vec<(&str, String)> = target
        .environment
        .iter()
        .map(|environment| ("environment", environment.clone()))
        .collect();
    let mut sign_files = Vec::new();
    for file in files {
        let mut entry = richness(&file.content);
        entry["path"] = json!(file.path);
        entry["sizeBytes"] = json!(file.content.len());
        entry["sha256"] = json!(file.hash);
        sign_files.push(entry);
    }
    let signed = client
        .json(
            client
                .request(Method::POST, &format!("{base}/sign"))
                .query(&environment_query)
                .header(CONTENT_TYPE, "application/json")
                .header("x-interfere-source-map-compression", "gzip")
                .timeout(Duration::from_secs(60))
                .body(json!({ "files": sign_files }).to_string()),
            RETRIES,
        )
        .await?;
    let capability = batch_capability(signed.get("batchUpload"))?;
    let uploads = signed["uploads"].as_array().cloned().unwrap_or_default();
    let expected: HashSet<&str> = files.iter().map(|file| file.path.as_str()).collect();
    let returned: HashSet<&str> = uploads
        .iter()
        .filter_map(|upload| upload["path"].as_str())
        .collect();
    if uploads.len() != files.len() || returned != expected {
        return Err(CliError::Validation(
            "The source-map server returned a different batch than was signed.".into(),
        ));
    }
    let present: HashSet<&str> = uploads
        .iter()
        .filter(|upload| upload["present"] == true)
        .filter_map(|upload| upload["path"].as_str())
        .collect();
    let session = Session {
        client,
        slug: slug.clone(),
        environment: target.environment.clone(),
        expires_at: signed["expiresAt"].as_u64().unwrap_or_default(),
        grant: signed["uploadGrant"].as_str().map(str::to_string),
        gzip: capability
            .as_ref()
            .is_some_and(|capability| capability.gzip),
    };
    session.remaining()?;
    let pending: Vec<(&str, &[u8])> = files
        .iter()
        .filter(|file| !present.contains(file.path.as_str()))
        .map(|file| (file.path.as_str(), file.content.as_slice()))
        .collect();
    let chunk_bytes = if session.gzip {
        CHUNK_BYTES
    } else {
        LEGACY_CHUNK_BYTES
    };
    for job in upload_jobs(&pending, capability.as_ref()) {
        match job {
            Job::Batch(indices) => {
                let chunks: Vec<Value> = indices
                    .iter()
                    .map(|index| batch_entry(pending[*index].0, pending[*index].1))
                    .collect();
                session
                    .put(
                        &format!("{base}/batch"),
                        &[],
                        json!({ "chunks": chunks }).to_string().into_bytes(),
                        &[("content-type", "application/json".into())],
                    )
                    .await?;
            }
            Job::Single(index) => {
                let (path, content) = pending[index];
                for (number, chunk) in content.chunks(chunk_bytes).enumerate() {
                    session
                        .put(
                            &base,
                            &[
                                ("path", path.to_string()),
                                ("offset", (number * chunk_bytes).to_string()),
                            ],
                            chunk.to_vec(),
                            &[
                                ("content-type", "application/octet-stream".into()),
                                ("x-interfere-source-map-size", chunk.len().to_string()),
                            ],
                        )
                        .await?;
                }
            }
        }
    }
    let finalize_files: Vec<Value> = files
        .iter()
        .map(|file| {
            json!({
                "path": file.path,
                "hash": file.hash,
                "debugId": file.debug_id,
                "chunkUrl": file.chunk_url,
            })
        })
        .collect();
    let accepted = client
        .json(
            client
                .request(Method::POST, &format!("{base}/finalize"))
                .query(&environment_query)
                .header(CONTENT_TYPE, "application/json")
                .timeout(session.remaining()?)
                .body(
                    json!({
                        "bundler": bundler,
                        "sourceFileCount": files.len(),
                        "files": finalize_files,
                    })
                    .to_string(),
                ),
            RETRIES,
        )
        .await?;
    if accepted["ok"] != true || accepted["fileCount"].as_u64() != Some(files.len() as u64) {
        return Err(CliError::Validation(format!(
            "The source-map server did not accept the complete batch: {accepted}"
        )));
    }
    Ok((session.slug, present.len()))
}

#[cfg(test)]
#[path = "sourcemaps_test.rs"]
mod tests;
