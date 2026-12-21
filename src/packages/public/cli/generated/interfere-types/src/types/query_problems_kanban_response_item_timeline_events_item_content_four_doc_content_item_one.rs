pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneAttrs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<Option<serde_json::Value>>>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneBuilder {
    attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneAttrs>,
    content: Option<Vec<Option<serde_json::Value>>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneBuilder {
    pub fn attrs(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn content(mut self, value: Vec<Option<serde_json::Value>>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOneBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne {
            attrs: self.attrs,
            content: self.content,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
