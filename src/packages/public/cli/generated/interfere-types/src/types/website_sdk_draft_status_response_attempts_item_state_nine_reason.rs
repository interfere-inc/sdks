pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateNineReason {
    AlreadyConfigured,
    NoDiff,
    SourceNotFound,
    AlreadyFixed,
    InsufficientEvidence,
    AgentNeverFinished,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebsiteSdkDraftStatusResponseAttemptsItemStateNineReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AlreadyConfigured => serializer.serialize_str("already_configured"),
            Self::NoDiff => serializer.serialize_str("no_diff"),
            Self::SourceNotFound => serializer.serialize_str("source_not_found"),
            Self::AlreadyFixed => serializer.serialize_str("already_fixed"),
            Self::InsufficientEvidence => serializer.serialize_str("insufficient_evidence"),
            Self::AgentNeverFinished => serializer.serialize_str("agent_never_finished"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebsiteSdkDraftStatusResponseAttemptsItemStateNineReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "already_configured" => Ok(Self::AlreadyConfigured),
            "no_diff" => Ok(Self::NoDiff),
            "source_not_found" => Ok(Self::SourceNotFound),
            "already_fixed" => Ok(Self::AlreadyFixed),
            "insufficient_evidence" => Ok(Self::InsufficientEvidence),
            "agent_never_finished" => Ok(Self::AgentNeverFinished),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateNineReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyConfigured => write!(f, "already_configured"),
            Self::NoDiff => write!(f, "no_diff"),
            Self::SourceNotFound => write!(f, "source_not_found"),
            Self::AlreadyFixed => write!(f, "already_fixed"),
            Self::InsufficientEvidence => write!(f, "insufficient_evidence"),
            Self::AgentNeverFinished => write!(f, "agent_never_finished"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
