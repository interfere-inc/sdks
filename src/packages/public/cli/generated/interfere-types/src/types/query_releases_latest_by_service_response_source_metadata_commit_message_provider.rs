pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryReleasesLatestByServiceResponseSourceMetadataCommitMessageProvider {
    #[serde(rename = "observed")]
    Observed,
}
impl fmt::Display for QueryReleasesLatestByServiceResponseSourceMetadataCommitMessageProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Observed => "observed",
        };
        write!(f, "{}", s)
    }
}
