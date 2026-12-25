pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryFindingsListByProblemResponseItemDetailsVerdict {
    Confirmed,
    Unclear,
    Unchecked,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryFindingsListByProblemResponseItemDetailsVerdict {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Confirmed => serializer.serialize_str("confirmed"),
            Self::Unclear => serializer.serialize_str("unclear"),
            Self::Unchecked => serializer.serialize_str("unchecked"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryFindingsListByProblemResponseItemDetailsVerdict {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "confirmed" => Ok(Self::Confirmed),
            "unclear" => Ok(Self::Unclear),
            "unchecked" => Ok(Self::Unchecked),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryFindingsListByProblemResponseItemDetailsVerdict {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Confirmed => write!(f, "confirmed"),
            Self::Unclear => write!(f, "unclear"),
            Self::Unchecked => write!(f, "unchecked"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
