pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId {
    #[serde(default)]
    pub version: String,
    #[serde(rename = "fixReleaseId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix_release_id: Option<String>,
    #[serde(rename = "recurredOnReleaseId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurred_on_release_id: Option<String>,
    #[serde(rename = "findingId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finding_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseIdRecurrence>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseIdBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseIdBuilder {
    version: Option<String>,
    fix_release_id: Option<String>,
    recurred_on_release_id: Option<String>,
    finding_id: Option<String>,
    recurrence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseIdRecurrence>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseIdBuilder {
    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn fix_release_id(mut self, value: impl Into<String>) -> Self {
        self.fix_release_id = Some(value.into());
        self
    }

    pub fn recurred_on_release_id(mut self, value: impl Into<String>) -> Self {
        self.recurred_on_release_id = Some(value.into());
        self
    }

    pub fn finding_id(mut self, value: impl Into<String>) -> Self {
        self.finding_id = Some(value.into());
        self
    }

    pub fn recurrence(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseIdRecurrence) -> Self {
        self.recurrence = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`version`](QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseIdBuilder::version)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId {
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
            fix_release_id: self.fix_release_id,
            recurred_on_release_id: self.recurred_on_release_id,
            finding_id: self.finding_id,
            recurrence: self.recurrence,
        })
    }
}
