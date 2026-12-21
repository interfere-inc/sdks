pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType {
    #[serde(default)]
    pub attrs: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeAttrs,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeBuilder {
    attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeAttrs>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeBuilder {
    pub fn attrs(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attrs`](QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeBuilder::attrs)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemTypeBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType {
            attrs: self.attrs.ok_or_else(|| BuildError::missing_field("attrs"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
