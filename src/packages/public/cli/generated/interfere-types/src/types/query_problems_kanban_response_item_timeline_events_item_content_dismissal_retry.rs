pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetry {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetryKind,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetry {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetryBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetryBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetryKind>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetryBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetryKind) -> Self {
        self.kind = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetry`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetryBuilder::kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetry, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetry {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
