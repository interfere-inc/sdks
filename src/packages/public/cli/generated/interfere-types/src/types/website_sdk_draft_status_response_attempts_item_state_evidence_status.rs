pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceStatus {
    #[serde(rename = "merged")]
    Merged,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Merged => "merged",
        };
        write!(f, "{}", s)
    }
}
