pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen {
    pub release: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteenRelease>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteenBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteenBuilder {
    release: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteenRelease>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteenBuilder {
    pub fn release(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteenRelease) -> Self {
        self.release = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen`].
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen {
            release: self.release,
        })
    }
}
