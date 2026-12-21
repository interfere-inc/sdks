pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType {
    #[serde(default)]
    pub attrs: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeAttrs,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeBuilder {
    attrs: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeAttrs>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeBuilder {
    pub fn attrs(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attrs`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeBuilder::attrs)
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemTypeBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType {
            attrs: self.attrs.ok_or_else(|| BuildError::missing_field("attrs"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
