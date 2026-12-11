pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PageTenantsRequestArgsSort {
    Domain,
    LastSeen,
    Name,
    Tier,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PageTenantsRequestArgsSort {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Domain => serializer.serialize_str("domain"),
            Self::LastSeen => serializer.serialize_str("lastSeen"),
            Self::Name => serializer.serialize_str("name"),
            Self::Tier => serializer.serialize_str("tier"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PageTenantsRequestArgsSort {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "domain" => Ok(Self::Domain),
            "lastSeen" => Ok(Self::LastSeen),
            "name" => Ok(Self::Name),
            "tier" => Ok(Self::Tier),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PageTenantsRequestArgsSort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain => write!(f, "domain"),
            Self::LastSeen => write!(f, "lastSeen"),
            Self::Name => write!(f, "name"),
            Self::Tier => write!(f, "tier"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
