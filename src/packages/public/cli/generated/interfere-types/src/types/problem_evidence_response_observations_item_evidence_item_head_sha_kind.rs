pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaKind {
    #[serde(rename = "pull-request")]
    PullRequest,
}
impl fmt::Display for ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::PullRequest => "pull-request",
        };
        write!(f, "{}", s)
    }
}
