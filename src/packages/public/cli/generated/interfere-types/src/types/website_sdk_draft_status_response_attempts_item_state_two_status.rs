pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateTwoStatus {
    #[serde(rename = "dispatched")]
    Dispatched,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateTwoStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Dispatched => "dispatched",
        };
        write!(f, "{}", s)
    }
}
