pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    pub reason: QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionReason,
    #[serde(default)]
    pub locations: Vec<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrection {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionBuilder {
    supersedes: Option<String>,
    reason: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionReason>,
    locations: Option<Vec<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionBuilder {
    pub fn supersedes(mut self, value: impl Into<String>) -> Self {
        self.supersedes = Some(value.into());
        self
    }

    pub fn reason(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn locations(mut self, value: Vec<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>) -> Self {
        self.locations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrection`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionBuilder::reason)
    /// - [`locations`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrectionBuilder::locations)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrection, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseCorrection {
            supersedes: self.supersedes,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            locations: self.locations.ok_or_else(|| BuildError::missing_field("locations"))?,
        })
    }
}
