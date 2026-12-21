pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindService {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindService {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindServiceBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindServiceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindServiceBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindServiceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindService`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindServiceBuilder::id)
    /// - [`name`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindServiceBuilder::name)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindService, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindService {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
