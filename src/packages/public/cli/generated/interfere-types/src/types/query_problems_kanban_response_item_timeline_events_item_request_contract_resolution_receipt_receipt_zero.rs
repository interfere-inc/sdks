pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZeroKind,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZeroBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZeroBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZeroKind>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZeroBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZeroKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZeroBuilder::kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
