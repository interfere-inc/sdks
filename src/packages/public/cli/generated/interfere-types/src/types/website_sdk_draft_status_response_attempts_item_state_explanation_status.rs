pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationStatus {
    #[serde(rename = "refused")]
    Refused,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Refused => "refused",
        };
        write!(f, "{}", s)
    }
}
