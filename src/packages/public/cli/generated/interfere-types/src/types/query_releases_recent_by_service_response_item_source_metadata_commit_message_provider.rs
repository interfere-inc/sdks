pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryReleasesRecentByServiceResponseItemSourceMetadataCommitMessageProvider {
    #[serde(rename = "observed")]
    Observed,
}
impl fmt::Display for QueryReleasesRecentByServiceResponseItemSourceMetadataCommitMessageProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Observed => "observed",
        };
        write!(f, "{}", s)
    }
}
