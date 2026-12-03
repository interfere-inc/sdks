pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ConflictErrorBodyCodeCode {
    #[serde(rename = "FEEDBACK_CONFLICT")]
    FeedbackConflict,
}
impl fmt::Display for ConflictErrorBodyCodeCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::FeedbackConflict => "FEEDBACK_CONFLICT",
        };
        write!(f, "{}", s)
    }
}
