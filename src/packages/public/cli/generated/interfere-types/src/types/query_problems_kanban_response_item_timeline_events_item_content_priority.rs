pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityBasis>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub priority: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityPriority>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityBuilder {
    basis: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityBasis>,
    priority: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityPriority>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityBuilder {
    pub fn basis(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityBasis) -> Self {
        self.basis = Some(value);
        self
    }

    pub fn priority(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentPriorityPriority) -> Self {
        self.priority = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority`].
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority {
            basis: self.basis,
            priority: self.priority,
        })
    }
}
