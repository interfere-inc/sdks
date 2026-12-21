pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZeroKind,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZeroBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZeroBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZeroKind>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZeroBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZeroKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZeroBuilder::kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
