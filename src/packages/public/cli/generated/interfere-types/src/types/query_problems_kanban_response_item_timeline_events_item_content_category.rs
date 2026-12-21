pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory {
    pub category: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCategoryCategory>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCategoryBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCategoryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCategoryBuilder {
    category: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCategoryCategory>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCategoryBuilder {
    pub fn category(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCategoryCategory) -> Self {
        self.category = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory`].
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory {
            category: self.category,
        })
    }
}
