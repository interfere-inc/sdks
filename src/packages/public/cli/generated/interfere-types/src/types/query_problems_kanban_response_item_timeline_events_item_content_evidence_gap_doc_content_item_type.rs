pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType {
    #[serde(default)]
    pub attrs: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeAttrs,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeBuilder {
    attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeAttrs>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeBuilder {
    pub fn attrs(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attrs`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeBuilder::attrs)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemTypeBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType {
            attrs: self.attrs.ok_or_else(|| BuildError::missing_field("attrs"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
