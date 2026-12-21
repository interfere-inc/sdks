pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDoc {
    #[serde(default)]
    pub content: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItem>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDoc {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocBuilder {
    content: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItem>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocBuilder {
    pub fn content(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDoc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocBuilder::content)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDoc, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDoc {
            content: self.content.ok_or_else(|| BuildError::missing_field("content"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
