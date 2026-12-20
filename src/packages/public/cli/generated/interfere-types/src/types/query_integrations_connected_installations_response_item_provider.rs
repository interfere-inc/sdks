pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsConnectedInstallationsResponseItemProvider {
    Github,
    GheCloud,
    GheServer,
    Vercel,
    Cloudflare,
    Slack,
    Cli,
    Mcp,
    Opentelemetry,
    Linear,
    Attio,
    Hubspot,
    Pylon,
    Cursor,
    Claude,
    Codex,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryIntegrationsConnectedInstallationsResponseItemProvider {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Github => serializer.serialize_str("github"),
            Self::GheCloud => serializer.serialize_str("ghe_cloud"),
            Self::GheServer => serializer.serialize_str("ghe_server"),
            Self::Vercel => serializer.serialize_str("vercel"),
            Self::Cloudflare => serializer.serialize_str("cloudflare"),
            Self::Slack => serializer.serialize_str("slack"),
            Self::Cli => serializer.serialize_str("cli"),
            Self::Mcp => serializer.serialize_str("mcp"),
            Self::Opentelemetry => serializer.serialize_str("opentelemetry"),
            Self::Linear => serializer.serialize_str("linear"),
            Self::Attio => serializer.serialize_str("attio"),
            Self::Hubspot => serializer.serialize_str("hubspot"),
            Self::Pylon => serializer.serialize_str("pylon"),
            Self::Cursor => serializer.serialize_str("cursor"),
            Self::Claude => serializer.serialize_str("claude"),
            Self::Codex => serializer.serialize_str("codex"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryIntegrationsConnectedInstallationsResponseItemProvider {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "github" => Ok(Self::Github),
            "ghe_cloud" => Ok(Self::GheCloud),
            "ghe_server" => Ok(Self::GheServer),
            "vercel" => Ok(Self::Vercel),
            "cloudflare" => Ok(Self::Cloudflare),
            "slack" => Ok(Self::Slack),
            "cli" => Ok(Self::Cli),
            "mcp" => Ok(Self::Mcp),
            "opentelemetry" => Ok(Self::Opentelemetry),
            "linear" => Ok(Self::Linear),
            "attio" => Ok(Self::Attio),
            "hubspot" => Ok(Self::Hubspot),
            "pylon" => Ok(Self::Pylon),
            "cursor" => Ok(Self::Cursor),
            "claude" => Ok(Self::Claude),
            "codex" => Ok(Self::Codex),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryIntegrationsConnectedInstallationsResponseItemProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Github => write!(f, "github"),
            Self::GheCloud => write!(f, "ghe_cloud"),
            Self::GheServer => write!(f, "ghe_server"),
            Self::Vercel => write!(f, "vercel"),
            Self::Cloudflare => write!(f, "cloudflare"),
            Self::Slack => write!(f, "slack"),
            Self::Cli => write!(f, "cli"),
            Self::Mcp => write!(f, "mcp"),
            Self::Opentelemetry => write!(f, "opentelemetry"),
            Self::Linear => write!(f, "linear"),
            Self::Attio => write!(f, "attio"),
            Self::Hubspot => write!(f, "hubspot"),
            Self::Pylon => write!(f, "pylon"),
            Self::Cursor => write!(f, "cursor"),
            Self::Claude => write!(f, "claude"),
            Self::Codex => write!(f, "codex"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
