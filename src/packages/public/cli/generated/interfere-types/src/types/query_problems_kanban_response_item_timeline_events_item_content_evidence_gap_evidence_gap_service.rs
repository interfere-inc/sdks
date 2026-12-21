pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapService {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapService {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapServiceBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapServiceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapServiceBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapServiceBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapService`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapServiceBuilder::id)
    /// - [`name`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapServiceBuilder::name)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapService, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapService {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
