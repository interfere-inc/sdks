pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription {
    pub description: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentDescriptionBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentDescriptionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDescriptionBuilder {
    description: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDescriptionBuilder {
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription`].
    /// This method will fail if any of the following fields are not set:
    /// - [`description`](QueryProblemsKanbanResponseItemTimelineEventsItemContentDescriptionBuilder::description)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription {
            description: self.description.ok_or_else(|| BuildError::missing_field("description"))?,
        })
    }
}
