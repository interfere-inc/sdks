pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    pub reason: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionReason,
    #[serde(default)]
    pub locations: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrection {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder {
    supersedes: Option<String>,
    reason: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionReason>,
    locations: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder {
    pub fn supersedes(mut self, value: impl Into<String>) -> Self {
        self.supersedes = Some(value.into());
        self
    }

    pub fn reason(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn locations(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>) -> Self {
        self.locations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrection`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder::reason)
    /// - [`locations`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder::locations)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrection, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrection {
            supersedes: self.supersedes,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            locations: self.locations.ok_or_else(|| BuildError::missing_field("locations"))?,
        })
    }
}
