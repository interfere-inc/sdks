pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen {
    pub release: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenRelease>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenBuilder {
    release: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenRelease>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenBuilder {
    pub fn release(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenRelease) -> Self {
        self.release = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen`].
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen {
            release: self.release,
        })
    }
}
