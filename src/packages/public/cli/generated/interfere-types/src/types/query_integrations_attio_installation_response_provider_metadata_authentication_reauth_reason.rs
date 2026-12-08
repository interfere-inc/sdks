pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsAttioInstallationResponseProviderMetadataAuthenticationReauthReason {
    #[serde(rename = "refresh_failing")]
    RefreshFailing,
}
impl fmt::Display for QueryIntegrationsAttioInstallationResponseProviderMetadataAuthenticationReauthReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RefreshFailing => "refresh_failing",
        };
        write!(f, "{}", s)
    }
}
