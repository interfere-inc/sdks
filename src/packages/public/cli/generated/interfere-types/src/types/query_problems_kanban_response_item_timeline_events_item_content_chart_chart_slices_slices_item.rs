pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItem {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub percent: f64,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItem {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItemBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItemBuilder {
    key: Option<String>,
    label: Option<String>,
    percent: Option<f64>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItemBuilder {
    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn percent(mut self, value: f64) -> Self {
        self.percent = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItemBuilder::key)
    /// - [`label`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItemBuilder::label)
    /// - [`percent`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItemBuilder::percent)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItem, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            label: self.label.ok_or_else(|| BuildError::missing_field("label"))?,
            percent: self.percent.ok_or_else(|| BuildError::missing_field("percent"))?,
        })
    }
}
