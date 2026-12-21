pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItem {
    #[serde(default)]
    pub repository: String,
    #[serde(default)]
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLines>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItem {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemBuilder {
    repository: Option<String>,
    path: Option<String>,
    lines: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLines>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemBuilder {
    pub fn repository(mut self, value: impl Into<String>) -> Self {
        self.repository = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn lines(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemLines) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`repository`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemBuilder::repository)
    /// - [`path`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItemBuilder::path)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItem, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrectionLocationsItem {
            repository: self.repository.ok_or_else(|| BuildError::missing_field("repository"))?,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            lines: self.lines,
        })
    }
}
