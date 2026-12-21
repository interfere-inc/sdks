pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindKind,
    #[serde(rename = "gapKind")]
    pub gap_kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindGapKind,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindKind>,
    gap_kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindGapKind>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn gap_kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindGapKind) -> Self {
        self.gap_kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindBuilder::kind)
    /// - [`gap_kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKindBuilder::gap_kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            gap_kind: self.gap_kind.ok_or_else(|| BuildError::missing_field("gap_kind"))?,
        })
    }
}
