pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernKind,
    #[serde(rename = "targetId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_id: Option<String>,
    pub concern: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernConcern,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernKind>,
    target_id: Option<String>,
    concern: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernConcern>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn target_id(mut self, value: impl Into<String>) -> Self {
        self.target_id = Some(value.into());
        self
    }

    pub fn concern(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernConcern) -> Self {
        self.concern = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernBuilder::kind)
    /// - [`concern`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcernBuilder::concern)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            target_id: self.target_id,
            concern: self.concern.ok_or_else(|| BuildError::missing_field("concern"))?,
        })
    }
}
