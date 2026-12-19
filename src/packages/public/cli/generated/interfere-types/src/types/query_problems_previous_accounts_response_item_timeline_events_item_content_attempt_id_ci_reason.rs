pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiReason {
    HumanPush,
    TimeBudget,
    NoCi,
    Refused,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::HumanPush => serializer.serialize_str("human_push"),
            Self::TimeBudget => serializer.serialize_str("time_budget"),
            Self::NoCi => serializer.serialize_str("no_ci"),
            Self::Refused => serializer.serialize_str("refused"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "human_push" => Ok(Self::HumanPush),
            "time_budget" => Ok(Self::TimeBudget),
            "no_ci" => Ok(Self::NoCi),
            "refused" => Ok(Self::Refused),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HumanPush => write!(f, "human_push"),
            Self::TimeBudget => write!(f, "time_budget"),
            Self::NoCi => write!(f, "no_ci"),
            Self::Refused => write!(f, "refused"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
