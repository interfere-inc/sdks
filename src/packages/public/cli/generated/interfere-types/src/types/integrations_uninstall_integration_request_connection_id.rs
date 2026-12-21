pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UninstallIntegrationRequestConnectionId {
    Github,
    GheCloud,
    GheServer,
    Vercel,
    Cloudflare,
    Slack,
    Linear,
    Attio,
    Hubspot,
    Pylon,
    Cli,
    Claude,
    Cursor,
    Mcp,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for UninstallIntegrationRequestConnectionId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Github => serializer.serialize_str("github"),
            Self::GheCloud => serializer.serialize_str("ghe_cloud"),
            Self::GheServer => serializer.serialize_str("ghe_server"),
            Self::Vercel => serializer.serialize_str("vercel"),
            Self::Cloudflare => serializer.serialize_str("cloudflare"),
            Self::Slack => serializer.serialize_str("slack"),
            Self::Linear => serializer.serialize_str("linear"),
            Self::Attio => serializer.serialize_str("attio"),
            Self::Hubspot => serializer.serialize_str("hubspot"),
            Self::Pylon => serializer.serialize_str("pylon"),
            Self::Cli => serializer.serialize_str("cli"),
            Self::Claude => serializer.serialize_str("claude"),
            Self::Cursor => serializer.serialize_str("cursor"),
            Self::Mcp => serializer.serialize_str("mcp"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for UninstallIntegrationRequestConnectionId {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "github" => Ok(Self::Github),
            "ghe_cloud" => Ok(Self::GheCloud),
            "ghe_server" => Ok(Self::GheServer),
            "vercel" => Ok(Self::Vercel),
            "cloudflare" => Ok(Self::Cloudflare),
            "slack" => Ok(Self::Slack),
            "linear" => Ok(Self::Linear),
            "attio" => Ok(Self::Attio),
            "hubspot" => Ok(Self::Hubspot),
            "pylon" => Ok(Self::Pylon),
            "cli" => Ok(Self::Cli),
            "claude" => Ok(Self::Claude),
            "cursor" => Ok(Self::Cursor),
            "mcp" => Ok(Self::Mcp),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for UninstallIntegrationRequestConnectionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Github => write!(f, "github"),
            Self::GheCloud => write!(f, "ghe_cloud"),
            Self::GheServer => write!(f, "ghe_server"),
            Self::Vercel => write!(f, "vercel"),
            Self::Cloudflare => write!(f, "cloudflare"),
            Self::Slack => write!(f, "slack"),
            Self::Linear => write!(f, "linear"),
            Self::Attio => write!(f, "attio"),
            Self::Hubspot => write!(f, "hubspot"),
            Self::Pylon => write!(f, "pylon"),
            Self::Cli => write!(f, "cli"),
            Self::Claude => write!(f, "claude"),
            Self::Cursor => write!(f, "cursor"),
            Self::Mcp => write!(f, "mcp"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
