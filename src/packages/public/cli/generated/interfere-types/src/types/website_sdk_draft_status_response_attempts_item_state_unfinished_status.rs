pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedStatus {
    #[serde(rename = "drafted")]
    Drafted,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Drafted => "drafted",
        };
        write!(f, "{}", s)
    }
}
