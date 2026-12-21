pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHold {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldKind,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHold {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldBuilder {
    category: Option<String>,
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldKind>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldBuilder {
    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHold`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHoldBuilder::kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHold, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapHold {
            category: self.category,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
