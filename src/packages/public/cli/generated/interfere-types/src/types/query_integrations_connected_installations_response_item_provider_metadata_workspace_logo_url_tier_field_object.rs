pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlTierFieldObject {
    Companies,
    Workspaces,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlTierFieldObject {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Companies => serializer.serialize_str("companies"),
            Self::Workspaces => serializer.serialize_str("workspaces"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlTierFieldObject {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "companies" => Ok(Self::Companies),
            "workspaces" => Ok(Self::Workspaces),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlTierFieldObject {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Companies => write!(f, "companies"),
            Self::Workspaces => write!(f, "workspaces"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
