pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep {
    Codeowner,
    ServiceOwner,
    FingerprintHandler,
    ServiceHandler,
    BestMatch,
    DefaultTriager,
    WorkspaceOwner,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Codeowner => serializer.serialize_str("codeowner"),
            Self::ServiceOwner => serializer.serialize_str("service-owner"),
            Self::FingerprintHandler => serializer.serialize_str("fingerprint-handler"),
            Self::ServiceHandler => serializer.serialize_str("service-handler"),
            Self::BestMatch => serializer.serialize_str("best-match"),
            Self::DefaultTriager => serializer.serialize_str("default-triager"),
            Self::WorkspaceOwner => serializer.serialize_str("workspace-owner"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "codeowner" => Ok(Self::Codeowner),
            "service-owner" => Ok(Self::ServiceOwner),
            "fingerprint-handler" => Ok(Self::FingerprintHandler),
            "service-handler" => Ok(Self::ServiceHandler),
            "best-match" => Ok(Self::BestMatch),
            "default-triager" => Ok(Self::DefaultTriager),
            "workspace-owner" => Ok(Self::WorkspaceOwner),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Codeowner => write!(f, "codeowner"),
            Self::ServiceOwner => write!(f, "service-owner"),
            Self::FingerprintHandler => write!(f, "fingerprint-handler"),
            Self::ServiceHandler => write!(f, "service-handler"),
            Self::BestMatch => write!(f, "best-match"),
            Self::DefaultTriager => write!(f, "default-triager"),
            Self::WorkspaceOwner => write!(f, "workspace-owner"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
