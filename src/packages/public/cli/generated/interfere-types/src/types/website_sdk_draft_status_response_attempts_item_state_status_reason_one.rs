pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne {
    #[serde(rename = "repository_too_large")]
    RepositoryTooLarge,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::RepositoryTooLarge => "repository_too_large",
        };
        write!(f, "{}", s)
    }
}
