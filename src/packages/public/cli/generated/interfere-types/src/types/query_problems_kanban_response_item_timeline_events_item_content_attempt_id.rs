pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId {
    #[serde(rename = "attemptId")]
    #[serde(default)]
    pub attempt_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCi>,
    #[serde(rename = "evidenceRequestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_request_id: Option<String>,
    pub state: QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdState,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdBuilder {
    attempt_id: Option<String>,
    ci: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCi>,
    evidence_request_id: Option<String>,
    state: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdState>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdBuilder {
    pub fn attempt_id(mut self, value: impl Into<String>) -> Self {
        self.attempt_id = Some(value.into());
        self
    }

    pub fn ci(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCi) -> Self {
        self.ci = Some(value);
        self
    }

    pub fn evidence_request_id(mut self, value: impl Into<String>) -> Self {
        self.evidence_request_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempt_id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdBuilder::attempt_id)
    /// - [`state`](QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdBuilder::state)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId {
            attempt_id: self.attempt_id.ok_or_else(|| BuildError::missing_field("attempt_id"))?,
            ci: self.ci,
            evidence_request_id: self.evidence_request_id,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
