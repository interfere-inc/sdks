pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsGithubInstallationResponseProviderMetadataOrganizationNameProvider {
    #[serde(rename = "pylon")]
    Pylon,
}
impl fmt::Display for QueryIntegrationsGithubInstallationResponseProviderMetadataOrganizationNameProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Pylon => "pylon",
        };
        write!(f, "{}", s)
    }
}
