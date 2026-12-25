pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemLanguage {
    Collector,
    Dotnet,
    Go,
    Java,
    Javascript,
    Php,
    Python,
    Ruby,
    Rust,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemLanguage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Collector => serializer.serialize_str("collector"),
            Self::Dotnet => serializer.serialize_str("dotnet"),
            Self::Go => serializer.serialize_str("go"),
            Self::Java => serializer.serialize_str("java"),
            Self::Javascript => serializer.serialize_str("javascript"),
            Self::Php => serializer.serialize_str("php"),
            Self::Python => serializer.serialize_str("python"),
            Self::Ruby => serializer.serialize_str("ruby"),
            Self::Rust => serializer.serialize_str("rust"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemLanguage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "collector" => Ok(Self::Collector),
            "dotnet" => Ok(Self::Dotnet),
            "go" => Ok(Self::Go),
            "java" => Ok(Self::Java),
            "javascript" => Ok(Self::Javascript),
            "php" => Ok(Self::Php),
            "python" => Ok(Self::Python),
            "ruby" => Ok(Self::Ruby),
            "rust" => Ok(Self::Rust),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Collector => write!(f, "collector"),
            Self::Dotnet => write!(f, "dotnet"),
            Self::Go => write!(f, "go"),
            Self::Java => write!(f, "java"),
            Self::Javascript => write!(f, "javascript"),
            Self::Php => write!(f, "php"),
            Self::Python => write!(f, "python"),
            Self::Ruby => write!(f, "ruby"),
            Self::Rust => write!(f, "rust"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
