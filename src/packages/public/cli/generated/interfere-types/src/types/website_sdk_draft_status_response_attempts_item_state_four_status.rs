pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateFourStatus {
    #[serde(rename = "validating")]
    Validating,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateFourStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Validating => "validating",
        };
        write!(f, "{}", s)
    }
}
