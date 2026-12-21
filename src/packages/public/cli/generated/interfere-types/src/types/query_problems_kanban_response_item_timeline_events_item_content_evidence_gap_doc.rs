pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDoc {
    #[serde(default)]
    pub content: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItem>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDoc {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocBuilder {
    content: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItem>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocBuilder {
    pub fn content(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDoc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocBuilder::content)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDoc, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDoc {
            content: self.content.ok_or_else(|| BuildError::missing_field("content"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
