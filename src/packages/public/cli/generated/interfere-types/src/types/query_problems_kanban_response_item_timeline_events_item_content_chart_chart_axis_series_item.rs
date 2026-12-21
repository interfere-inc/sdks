pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItem {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub values: Vec<Option<serde_json::Value>>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItem {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItemBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItemBuilder {
    key: Option<String>,
    label: Option<String>,
    values: Option<Vec<Option<serde_json::Value>>>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItemBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn values(mut self, value: Vec<Option<serde_json::Value>>) -> Self {
        self.values = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItemBuilder::key)
    /// - [`label`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItemBuilder::label)
    /// - [`values`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItemBuilder::values)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItem, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxisSeriesItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            label: self.label.ok_or_else(|| BuildError::missing_field("label"))?,
            values: self.values.ok_or_else(|| BuildError::missing_field("values"))?,
        })
    }
}
