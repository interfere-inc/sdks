pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDoc {
    #[serde(default)]
    pub content: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItem>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDoc {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocBuilder {
    content: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItem>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocBuilder {
    pub fn content(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDoc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocBuilder::content)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDoc, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDoc {
            content: self.content.ok_or_else(|| BuildError::missing_field("content"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
