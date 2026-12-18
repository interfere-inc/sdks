pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EditableProblemsRequestArgsBasis {
    Status,
    Evidence,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for EditableProblemsRequestArgsBasis {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Status => serializer.serialize_str("status"),
            Self::Evidence => serializer.serialize_str("evidence"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for EditableProblemsRequestArgsBasis {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "status" => Ok(Self::Status),
            "evidence" => Ok(Self::Evidence),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for EditableProblemsRequestArgsBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Status => write!(f, "status"),
            Self::Evidence => write!(f, "evidence"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
