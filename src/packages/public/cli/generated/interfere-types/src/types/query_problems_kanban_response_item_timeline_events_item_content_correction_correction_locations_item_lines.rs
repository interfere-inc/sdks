pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLines {
    #[serde(default)]
    pub start: i64,
    #[serde(default)]
    pub end: i64,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLines {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLinesBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLinesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLinesBuilder {
    start: Option<i64>,
    end: Option<i64>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLinesBuilder {
    pub fn start(mut self, value: i64) -> Self {
        self.start = Some(value);
        self
    }

    pub fn end(mut self, value: i64) -> Self {
        self.end = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLines`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLinesBuilder::start)
    /// - [`end`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLinesBuilder::end)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLines, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLines {
            start: self.start.ok_or_else(|| BuildError::missing_field("start"))?,
            end: self.end.ok_or_else(|| BuildError::missing_field("end"))?,
        })
    }
}
