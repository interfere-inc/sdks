pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemReason {
    Library,
    NotRecognized,
    Ambiguous,
    AlreadyConfigured,
    NotSupported,
    FolderLimit,
    NotApplied,
    GuestUnclassified,
    NotAService,
    OutsideWorkspaceList,
    TooDeep,
    UnsupportedRuntime,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Library => serializer.serialize_str("library"),
            Self::NotRecognized => serializer.serialize_str("not_recognized"),
            Self::Ambiguous => serializer.serialize_str("ambiguous"),
            Self::AlreadyConfigured => serializer.serialize_str("already_configured"),
            Self::NotSupported => serializer.serialize_str("not_supported"),
            Self::FolderLimit => serializer.serialize_str("folder_limit"),
            Self::NotApplied => serializer.serialize_str("not_applied"),
            Self::GuestUnclassified => serializer.serialize_str("guest_unclassified"),
            Self::NotAService => serializer.serialize_str("not_a_service"),
            Self::OutsideWorkspaceList => serializer.serialize_str("outside_workspace_list"),
            Self::TooDeep => serializer.serialize_str("too_deep"),
            Self::UnsupportedRuntime => serializer.serialize_str("unsupported_runtime"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "library" => Ok(Self::Library),
            "not_recognized" => Ok(Self::NotRecognized),
            "ambiguous" => Ok(Self::Ambiguous),
            "already_configured" => Ok(Self::AlreadyConfigured),
            "not_supported" => Ok(Self::NotSupported),
            "folder_limit" => Ok(Self::FolderLimit),
            "not_applied" => Ok(Self::NotApplied),
            "guest_unclassified" => Ok(Self::GuestUnclassified),
            "not_a_service" => Ok(Self::NotAService),
            "outside_workspace_list" => Ok(Self::OutsideWorkspaceList),
            "too_deep" => Ok(Self::TooDeep),
            "unsupported_runtime" => Ok(Self::UnsupportedRuntime),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Library => write!(f, "library"),
            Self::NotRecognized => write!(f, "not_recognized"),
            Self::Ambiguous => write!(f, "ambiguous"),
            Self::AlreadyConfigured => write!(f, "already_configured"),
            Self::NotSupported => write!(f, "not_supported"),
            Self::FolderLimit => write!(f, "folder_limit"),
            Self::NotApplied => write!(f, "not_applied"),
            Self::GuestUnclassified => write!(f, "guest_unclassified"),
            Self::NotAService => write!(f, "not_a_service"),
            Self::OutsideWorkspaceList => write!(f, "outside_workspace_list"),
            Self::TooDeep => write!(f, "too_deep"),
            Self::UnsupportedRuntime => write!(f, "unsupported_runtime"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
