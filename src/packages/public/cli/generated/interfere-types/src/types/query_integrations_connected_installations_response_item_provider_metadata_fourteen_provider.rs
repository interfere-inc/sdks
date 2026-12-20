pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenProvider {
    #[serde(rename = "claude")]
    Claude,
}
impl fmt::Display for QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Claude => "claude",
        };
        write!(f, "{}", s)
    }
}
