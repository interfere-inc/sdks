pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateTenReason {
    UnsupportedRecipe,
    UnsupportedRepository,
    AmbiguousDirectory,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebsiteSdkDraftStatusResponseAttemptsItemStateTenReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::UnsupportedRecipe => serializer.serialize_str("unsupported_recipe"),
            Self::UnsupportedRepository => serializer.serialize_str("unsupported_repository"),
            Self::AmbiguousDirectory => serializer.serialize_str("ambiguous_directory"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebsiteSdkDraftStatusResponseAttemptsItemStateTenReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "unsupported_recipe" => Ok(Self::UnsupportedRecipe),
            "unsupported_repository" => Ok(Self::UnsupportedRepository),
            "ambiguous_directory" => Ok(Self::AmbiguousDirectory),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateTenReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedRecipe => write!(f, "unsupported_recipe"),
            Self::UnsupportedRepository => write!(f, "unsupported_repository"),
            Self::AmbiguousDirectory => write!(f, "ambiguous_directory"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
