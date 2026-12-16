pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason {
    SandboxFailed,
    ValidationFailed,
    PublishFailed,
    RepositoryTooLarge,
    TimedOut,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::SandboxFailed => serializer.serialize_str("sandbox_failed"),
            Self::ValidationFailed => serializer.serialize_str("validation_failed"),
            Self::PublishFailed => serializer.serialize_str("publish_failed"),
            Self::RepositoryTooLarge => serializer.serialize_str("repository_too_large"),
            Self::TimedOut => serializer.serialize_str("timed_out"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "sandbox_failed" => Ok(Self::SandboxFailed),
            "validation_failed" => Ok(Self::ValidationFailed),
            "publish_failed" => Ok(Self::PublishFailed),
            "repository_too_large" => Ok(Self::RepositoryTooLarge),
            "timed_out" => Ok(Self::TimedOut),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SandboxFailed => write!(f, "sandbox_failed"),
            Self::ValidationFailed => write!(f, "validation_failed"),
            Self::PublishFailed => write!(f, "publish_failed"),
            Self::RepositoryTooLarge => write!(f, "repository_too_large"),
            Self::TimedOut => write!(f, "timed_out"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
