pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainProvider {
    #[serde(rename = "hubspot")]
    Hubspot,
}
impl fmt::Display for QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Hubspot => "hubspot",
        };
        write!(f, "{}", s)
    }
}
