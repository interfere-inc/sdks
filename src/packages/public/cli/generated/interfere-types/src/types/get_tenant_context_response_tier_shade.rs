pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GetTenantContextResponseTierShade {
    Blue,
    Gray,
    Grass,
    Purple,
    Red,
    Amber,
    Orange,
    Cyan,
    Tomato,
    Pink,
    Crimson,
    Plum,
    Violet,
    Indigo,
    Iris,
    Green,
    Gold,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for GetTenantContextResponseTierShade {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Blue => serializer.serialize_str("blue"),
            Self::Gray => serializer.serialize_str("gray"),
            Self::Grass => serializer.serialize_str("grass"),
            Self::Purple => serializer.serialize_str("purple"),
            Self::Red => serializer.serialize_str("red"),
            Self::Amber => serializer.serialize_str("amber"),
            Self::Orange => serializer.serialize_str("orange"),
            Self::Cyan => serializer.serialize_str("cyan"),
            Self::Tomato => serializer.serialize_str("tomato"),
            Self::Pink => serializer.serialize_str("pink"),
            Self::Crimson => serializer.serialize_str("crimson"),
            Self::Plum => serializer.serialize_str("plum"),
            Self::Violet => serializer.serialize_str("violet"),
            Self::Indigo => serializer.serialize_str("indigo"),
            Self::Iris => serializer.serialize_str("iris"),
            Self::Green => serializer.serialize_str("green"),
            Self::Gold => serializer.serialize_str("gold"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for GetTenantContextResponseTierShade {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "blue" => Ok(Self::Blue),
            "gray" => Ok(Self::Gray),
            "grass" => Ok(Self::Grass),
            "purple" => Ok(Self::Purple),
            "red" => Ok(Self::Red),
            "amber" => Ok(Self::Amber),
            "orange" => Ok(Self::Orange),
            "cyan" => Ok(Self::Cyan),
            "tomato" => Ok(Self::Tomato),
            "pink" => Ok(Self::Pink),
            "crimson" => Ok(Self::Crimson),
            "plum" => Ok(Self::Plum),
            "violet" => Ok(Self::Violet),
            "indigo" => Ok(Self::Indigo),
            "iris" => Ok(Self::Iris),
            "green" => Ok(Self::Green),
            "gold" => Ok(Self::Gold),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for GetTenantContextResponseTierShade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Blue => write!(f, "blue"),
            Self::Gray => write!(f, "gray"),
            Self::Grass => write!(f, "grass"),
            Self::Purple => write!(f, "purple"),
            Self::Red => write!(f, "red"),
            Self::Amber => write!(f, "amber"),
            Self::Orange => write!(f, "orange"),
            Self::Cyan => write!(f, "cyan"),
            Self::Tomato => write!(f, "tomato"),
            Self::Pink => write!(f, "pink"),
            Self::Crimson => write!(f, "crimson"),
            Self::Plum => write!(f, "plum"),
            Self::Violet => write!(f, "violet"),
            Self::Indigo => write!(f, "indigo"),
            Self::Iris => write!(f, "iris"),
            Self::Green => write!(f, "green"),
            Self::Gold => write!(f, "gold"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
