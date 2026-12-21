pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneAttrs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<Option<serde_json::Value>>>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneBuilder {
    attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneAttrs>,
    content: Option<Vec<Option<serde_json::Value>>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneBuilder {
    pub fn attrs(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn content(mut self, value: Vec<Option<serde_json::Value>>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOneBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne {
            attrs: self.attrs,
            content: self.content,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
