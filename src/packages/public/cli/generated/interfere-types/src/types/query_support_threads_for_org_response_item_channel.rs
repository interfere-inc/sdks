pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QuerySupportThreadsForOrgResponseItemChannel {
    Api,
    Chat,
    Discord,
    Email,
    Import,
    Internal,
    MsTeams,
    Slack,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QuerySupportThreadsForOrgResponseItemChannel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Api => serializer.serialize_str("API"),
            Self::Chat => serializer.serialize_str("CHAT"),
            Self::Discord => serializer.serialize_str("DISCORD"),
            Self::Email => serializer.serialize_str("EMAIL"),
            Self::Import => serializer.serialize_str("IMPORT"),
            Self::Internal => serializer.serialize_str("INTERNAL"),
            Self::MsTeams => serializer.serialize_str("MS_TEAMS"),
            Self::Slack => serializer.serialize_str("SLACK"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QuerySupportThreadsForOrgResponseItemChannel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "API" => Ok(Self::Api),
            "CHAT" => Ok(Self::Chat),
            "DISCORD" => Ok(Self::Discord),
            "EMAIL" => Ok(Self::Email),
            "IMPORT" => Ok(Self::Import),
            "INTERNAL" => Ok(Self::Internal),
            "MS_TEAMS" => Ok(Self::MsTeams),
            "SLACK" => Ok(Self::Slack),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QuerySupportThreadsForOrgResponseItemChannel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api => write!(f, "API"),
            Self::Chat => write!(f, "CHAT"),
            Self::Discord => write!(f, "DISCORD"),
            Self::Email => write!(f, "EMAIL"),
            Self::Import => write!(f, "IMPORT"),
            Self::Internal => write!(f, "INTERNAL"),
            Self::MsTeams => write!(f, "MS_TEAMS"),
            Self::Slack => write!(f, "SLACK"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
