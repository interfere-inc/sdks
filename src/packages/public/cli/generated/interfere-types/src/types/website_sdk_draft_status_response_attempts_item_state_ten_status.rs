pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateTenStatus {
    #[serde(rename = "unsupported")]
    Unsupported,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateTenStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Unsupported => "unsupported",
        };
        write!(f, "{}", s)
    }
}
