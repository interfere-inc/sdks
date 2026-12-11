pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryIntegrationsVercelInstallationResponseProviderMetadataTierFieldProvider {
    #[serde(rename = "attio")]
    Attio,
}
impl fmt::Display for QueryIntegrationsVercelInstallationResponseProviderMetadataTierFieldProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Attio => "attio",
        };
        write!(f, "{}", s)
    }
}
