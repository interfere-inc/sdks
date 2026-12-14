pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisAppliedSignalsItemKey {
    Agent,
    Reach,
    Share,
    Visibility,
    CriticalPath,
    Recovery,
    Trend,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisAppliedSignalsItemKey {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Agent => serializer.serialize_str("agent"),
            Self::Reach => serializer.serialize_str("reach"),
            Self::Share => serializer.serialize_str("share"),
            Self::Visibility => serializer.serialize_str("visibility"),
            Self::CriticalPath => serializer.serialize_str("criticalPath"),
            Self::Recovery => serializer.serialize_str("recovery"),
            Self::Trend => serializer.serialize_str("trend"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisAppliedSignalsItemKey {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "agent" => Ok(Self::Agent),
            "reach" => Ok(Self::Reach),
            "share" => Ok(Self::Share),
            "visibility" => Ok(Self::Visibility),
            "criticalPath" => Ok(Self::CriticalPath),
            "recovery" => Ok(Self::Recovery),
            "trend" => Ok(Self::Trend),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisAppliedSignalsItemKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Agent => write!(f, "agent"),
            Self::Reach => write!(f, "reach"),
            Self::Share => write!(f, "share"),
            Self::Visibility => write!(f, "visibility"),
            Self::CriticalPath => write!(f, "criticalPath"),
            Self::Recovery => write!(f, "recovery"),
            Self::Trend => write!(f, "trend"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
