pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateOneStatus {
    #[serde(rename = "accepted")]
    Accepted,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateOneStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Accepted => "accepted",
        };
        write!(f, "{}", s)
    }
}
