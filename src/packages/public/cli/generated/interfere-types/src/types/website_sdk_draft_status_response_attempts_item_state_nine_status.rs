pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateNineStatus {
    #[serde(rename = "no_op")]
    NoOp,
}
impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateNineStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::NoOp => "no_op",
        };
        write!(f, "{}", s)
    }
}
