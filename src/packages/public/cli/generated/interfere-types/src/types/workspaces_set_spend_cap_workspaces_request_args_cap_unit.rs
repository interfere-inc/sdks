pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SetSpendCapWorkspacesRequestArgsCapUnit {
    Credits,
    Dollars,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SetSpendCapWorkspacesRequestArgsCapUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Credits => serializer.serialize_str("credits"),
            Self::Dollars => serializer.serialize_str("dollars"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SetSpendCapWorkspacesRequestArgsCapUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "credits" => Ok(Self::Credits),
            "dollars" => Ok(Self::Dollars),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SetSpendCapWorkspacesRequestArgsCapUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Credits => write!(f, "credits"),
            Self::Dollars => write!(f, "dollars"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
