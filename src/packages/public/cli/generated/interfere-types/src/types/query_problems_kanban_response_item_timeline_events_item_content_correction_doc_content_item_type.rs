pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemType {
    #[serde(default)]
    pub attrs: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeAttrs,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemType {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeBuilder {
    attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeAttrs>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeBuilder {
    pub fn attrs(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attrs`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeBuilder::attrs)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemTypeBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemType, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemType {
            attrs: self.attrs.ok_or_else(|| BuildError::missing_field("attrs"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
