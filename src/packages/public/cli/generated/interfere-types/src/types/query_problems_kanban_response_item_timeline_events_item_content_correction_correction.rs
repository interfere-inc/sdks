pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    pub reason: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionReason,
    #[serde(default)]
    pub locations: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItem>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrection {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionBuilder {
    supersedes: Option<String>,
    reason: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionReason>,
    locations: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItem>>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionBuilder {
    pub fn supersedes(mut self, value: impl Into<String>) -> Self {
        self.supersedes = Some(value.into());
        self
    }

    pub fn reason(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn locations(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItem>) -> Self {
        self.locations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrection`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionBuilder::reason)
    /// - [`locations`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionBuilder::locations)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrection, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrection {
            supersedes: self.supersedes,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            locations: self.locations.ok_or_else(|| BuildError::missing_field("locations"))?,
        })
    }
}
