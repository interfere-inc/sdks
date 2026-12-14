pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// The business-critical flow the failure breaks: money for payment, checkout, billing or invoicing actions; auth for sign-in, sign-up or session access; data-loss when user data is lost or corrupted; none otherwise, including a failure on such a page that leaves its action working.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisAppliedAssessmentCriticalPath {
    Money,
    Auth,
    DataLoss,
    None,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisAppliedAssessmentCriticalPath {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Money => serializer.serialize_str("money"),
            Self::Auth => serializer.serialize_str("auth"),
            Self::DataLoss => serializer.serialize_str("data-loss"),
            Self::None => serializer.serialize_str("none"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisAppliedAssessmentCriticalPath {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "money" => Ok(Self::Money),
            "auth" => Ok(Self::Auth),
            "data-loss" => Ok(Self::DataLoss),
            "none" => Ok(Self::None),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisAppliedAssessmentCriticalPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Money => write!(f, "money"),
            Self::Auth => write!(f, "auth"),
            Self::DataLoss => write!(f, "data-loss"),
            Self::None => write!(f, "none"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
