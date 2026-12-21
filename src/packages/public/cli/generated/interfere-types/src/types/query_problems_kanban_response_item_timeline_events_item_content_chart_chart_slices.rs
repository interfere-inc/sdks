pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices {
    #[serde(default)]
    pub slices: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItem>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesBuilder {
    slices: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItem>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesBuilder {
    pub fn slices(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesSlicesItem>) -> Self {
        self.slices = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices`].
    /// This method will fail if any of the following fields are not set:
    /// - [`slices`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesBuilder::slices)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlicesBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices {
            slices: self.slices.ok_or_else(|| BuildError::missing_field("slices"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
