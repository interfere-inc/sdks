pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxis {
    #[serde(default)]
    pub end: String,
    #[serde(default)]
    pub start: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxis {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxisBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxisBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxisBuilder {
    end: Option<String>,
    start: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxisBuilder {
    pub fn end(mut self, value: impl Into<String>) -> Self {
        self.end = Some(value.into());
        self
    }

    pub fn start(mut self, value: impl Into<String>) -> Self {
        self.start = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxis`].
    /// This method will fail if any of the following fields are not set:
    /// - [`end`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxisBuilder::end)
    /// - [`start`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxisBuilder::start)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxis, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisAxis {
            end: self.end.ok_or_else(|| BuildError::missing_field("end"))?,
            start: self.start.ok_or_else(|| BuildError::missing_field("start"))?,
        })
    }
}
