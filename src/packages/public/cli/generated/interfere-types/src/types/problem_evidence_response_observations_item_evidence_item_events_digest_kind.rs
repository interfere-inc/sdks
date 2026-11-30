pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestKind {
    #[serde(rename = "replay-frames")]
    ReplayFrames,
}
impl fmt::Display for ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::ReplayFrames => "replay-frames",
        };
        write!(f, "{}", s)
    }
}
