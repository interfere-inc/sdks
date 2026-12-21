pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt {
    pub status: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtStatus,
    #[serde(default)]
    pub at: i64,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtBuilder {
    status: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtStatus>,
    at: Option<i64>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtBuilder {
    pub fn status(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn at(mut self, value: i64) -> Self {
        self.at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtBuilder::status)
    /// - [`at`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAtBuilder::at)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            at: self.at.ok_or_else(|| BuildError::missing_field("at"))?,
        })
    }
}
