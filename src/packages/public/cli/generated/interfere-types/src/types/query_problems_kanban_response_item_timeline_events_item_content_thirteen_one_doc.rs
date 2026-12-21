pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDoc {
    #[serde(default)]
    pub content: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItem>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDoc {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocBuilder {
    content: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItem>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocBuilder {
    pub fn content(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDoc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocBuilder::content)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDoc, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDoc {
            content: self.content.ok_or_else(|| BuildError::missing_field("content"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
