pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDoc {
    #[serde(default)]
    pub content: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItem>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDoc {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocBuilder {
    content: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItem>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocBuilder {
    pub fn content(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDoc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocBuilder::content)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDoc, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDoc {
            content: self.content.ok_or_else(|| BuildError::missing_field("content"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
