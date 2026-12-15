pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    pub reason: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionReason,
    #[serde(default)]
    pub locations: Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrection {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder {
    supersedes: Option<String>,
    reason: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionReason>,
    locations: Option<Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder {
    pub fn supersedes(mut self, value: impl Into<String>) -> Self {
        self.supersedes = Some(value.into());
        self
    }

    pub fn reason(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn locations(mut self, value: Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem>) -> Self {
        self.locations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrection`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder::reason)
    /// - [`locations`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionBuilder::locations)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrection, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrection {
            supersedes: self.supersedes,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            locations: self.locations.ok_or_else(|| BuildError::missing_field("locations"))?,
        })
    }
}
