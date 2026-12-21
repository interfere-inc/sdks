pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptStatus {
    #[serde(rename = "fulfilled")]
    Fulfilled,
}
impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Fulfilled => "fulfilled",
        };
        write!(f, "{}", s)
    }
}
