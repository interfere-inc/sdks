pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen {
    pub release: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentFourteenRelease>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentFourteenBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentFourteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentFourteenBuilder {
    release: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentFourteenRelease>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentFourteenBuilder {
    pub fn release(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentFourteenRelease) -> Self {
        self.release = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen`].
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen {
            release: self.release,
        })
    }
}
