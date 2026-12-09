pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteen {
    pub release: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenRelease>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteen {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenBuilder {
    release: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenRelease>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenBuilder {
    pub fn release(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenRelease) -> Self {
        self.release = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteen`].
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteen, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteen {
            release: self.release,
        })
    }
}
