pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindKind {
    #[serde(rename = "evidence")]
    Evidence,
}
impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Evidence => "evidence",
        };
        write!(f, "{}", s)
    }
}
