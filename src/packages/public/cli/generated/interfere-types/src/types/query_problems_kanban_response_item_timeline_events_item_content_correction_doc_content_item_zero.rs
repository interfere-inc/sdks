pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZero {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<Option<serde_json::Value>>>,
    pub r#type: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZeroType,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZero {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZeroBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZeroBuilder {
    content: Option<Vec<Option<serde_json::Value>>>,
    r#type: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZeroType>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZeroBuilder {
    pub fn content(mut self, value: Vec<Option<serde_json::Value>>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZeroBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZero, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDocContentItemZero {
            content: self.content,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
