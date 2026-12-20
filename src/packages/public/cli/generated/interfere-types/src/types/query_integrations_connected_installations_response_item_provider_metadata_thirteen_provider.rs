pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenProvider {
    #[serde(rename = "cursor")]
    Cursor,
}
impl fmt::Display for QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Cursor => "cursor",
        };
        write!(f, "{}", s)
    }
}
