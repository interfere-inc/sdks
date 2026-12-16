pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateThreeStatus {
    #[serde(rename = "generating")]
    Generating,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateThreeStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Generating => "generating",
        };
        write!(f, "{}", s)
    }
}
