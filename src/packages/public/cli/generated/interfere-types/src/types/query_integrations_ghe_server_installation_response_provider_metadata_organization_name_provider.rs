pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameProvider {
    #[serde(rename = "pylon")]
    Pylon,
}
impl fmt::Display for QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Pylon => "pylon",
        };
        write!(f, "{}", s)
    }
}
