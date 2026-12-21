pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub label: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItem {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItemBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItemBuilder {
    id: Option<String>,
    label: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItemBuilder::id)
    /// - [`label`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItemBuilder::label)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItem, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindOptionsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            label: self.label.ok_or_else(|| BuildError::missing_field("label"))?,
        })
    }
}
