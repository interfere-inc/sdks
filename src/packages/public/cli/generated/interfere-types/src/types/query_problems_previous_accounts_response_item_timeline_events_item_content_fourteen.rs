pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteen {
    pub release: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteenRelease>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteen {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteenBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteenBuilder {
    release: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteenRelease>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteenBuilder {
    pub fn release(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteenRelease) -> Self {
        self.release = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteen`].
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteen, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentFourteen {
            release: self.release,
        })
    }
}
