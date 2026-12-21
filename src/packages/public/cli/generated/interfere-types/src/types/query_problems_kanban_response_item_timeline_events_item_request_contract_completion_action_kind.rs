pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindKind,
    #[serde(rename = "actionKind")]
    pub action_kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindActionKind,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindKind>,
    action_kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindActionKind>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn action_kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindActionKind) -> Self {
        self.action_kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindBuilder::kind)
    /// - [`action_kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKindBuilder::action_kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            action_kind: self.action_kind.ok_or_else(|| BuildError::missing_field("action_kind"))?,
        })
    }
}
