pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiState {
    Checking,
    Passed,
    Failed,
    Unavailable,
    GaveUp,
    Repairing,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiState {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Checking => serializer.serialize_str("checking"),
            Self::Passed => serializer.serialize_str("passed"),
            Self::Failed => serializer.serialize_str("failed"),
            Self::Unavailable => serializer.serialize_str("unavailable"),
            Self::GaveUp => serializer.serialize_str("gave_up"),
            Self::Repairing => serializer.serialize_str("repairing"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiState {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "checking" => Ok(Self::Checking),
            "passed" => Ok(Self::Passed),
            "failed" => Ok(Self::Failed),
            "unavailable" => Ok(Self::Unavailable),
            "gave_up" => Ok(Self::GaveUp),
            "repairing" => Ok(Self::Repairing),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Checking => write!(f, "checking"),
            Self::Passed => write!(f, "passed"),
            Self::Failed => write!(f, "failed"),
            Self::Unavailable => write!(f, "unavailable"),
            Self::GaveUp => write!(f, "gave_up"),
            Self::Repairing => write!(f, "repairing"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
