pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldKind {
    #[serde(rename = "input-blocked")]
    InputBlocked,
}
impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::InputBlocked => "input-blocked",
        };
        write!(f, "{}", s)
    }
}
