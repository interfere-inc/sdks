pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<serde_json::Value>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLinesBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLinesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLinesBuilder {
    start: Option<serde_json::Value>,
    end: Option<serde_json::Value>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLinesBuilder {
    pub fn start(mut self, value: serde_json::Value) -> Self {
        self.start = Some(value);
        self
    }

    pub fn end(mut self, value: serde_json::Value) -> Self {
        self.end = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines`].
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines {
            start: self.start,
            end: self.end,
        })
    }
}
