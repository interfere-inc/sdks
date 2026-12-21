pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOne {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneAttrs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<Option<serde_json::Value>>>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOne {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneBuilder {
    attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneAttrs>,
    content: Option<Vec<Option<serde_json::Value>>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneBuilder {
    pub fn attrs(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn content(mut self, value: Vec<Option<serde_json::Value>>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOneBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOne, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemOne {
            attrs: self.attrs,
            content: self.content,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
