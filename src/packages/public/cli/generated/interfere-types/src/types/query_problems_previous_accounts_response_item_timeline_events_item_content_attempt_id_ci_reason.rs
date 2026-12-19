pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiReason {
    HumanPush,
    RoundCap,
    TimeBudget,
    NoProgress,
    NotFixable,
    NoCi,
    FailingOnBase,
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
            Self::RoundCap => serializer.serialize_str("round_cap"),
            Self::TimeBudget => serializer.serialize_str("time_budget"),
            Self::NoProgress => serializer.serialize_str("no_progress"),
            Self::NotFixable => serializer.serialize_str("not_fixable"),
            Self::NoCi => serializer.serialize_str("no_ci"),
            Self::FailingOnBase => serializer.serialize_str("failing_on_base"),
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
            "round_cap" => Ok(Self::RoundCap),
            "time_budget" => Ok(Self::TimeBudget),
            "no_progress" => Ok(Self::NoProgress),
            "not_fixable" => Ok(Self::NotFixable),
            "no_ci" => Ok(Self::NoCi),
            "failing_on_base" => Ok(Self::FailingOnBase),
            "refused" => Ok(Self::Refused),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCiReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HumanPush => write!(f, "human_push"),
            Self::RoundCap => write!(f, "round_cap"),
            Self::TimeBudget => write!(f, "time_budget"),
            Self::NoProgress => write!(f, "no_progress"),
            Self::NotFixable => write!(f, "not_fixable"),
            Self::NoCi => write!(f, "no_ci"),
            Self::FailingOnBase => write!(f, "failing_on_base"),
            Self::Refused => write!(f, "refused"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
