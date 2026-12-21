pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero {
    pub status: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZeroStatus,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZeroBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZeroBuilder {
    status: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZeroStatus>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZeroBuilder {
    pub fn status(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZeroStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZeroBuilder::status)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
