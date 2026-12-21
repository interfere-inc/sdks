pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle {
    pub title: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentTitleBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentTitleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentTitleBuilder {
    title: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentTitleBuilder {
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle`].
    /// This method will fail if any of the following fields are not set:
    /// - [`title`](QueryProblemsKanbanResponseItemTimelineEventsItemContentTitleBuilder::title)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle {
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
        })
    }
}
