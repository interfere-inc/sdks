pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId {
    #[serde(rename = "attemptId")]
    #[serde(default)]
    pub attempt_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdCi>,
    #[serde(rename = "evidenceRequestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_request_id: Option<String>,
    pub state: QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdState,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder {
    attempt_id: Option<String>,
    ci: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdCi>,
    evidence_request_id: Option<String>,
    state: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdState>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder {
    pub fn attempt_id(mut self, value: impl Into<String>) -> Self {
        self.attempt_id = Some(value.into());
        self
    }

    pub fn ci(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdCi) -> Self {
        self.ci = Some(value);
        self
    }

    pub fn evidence_request_id(mut self, value: impl Into<String>) -> Self {
        self.evidence_request_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempt_id`](QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder::attempt_id)
    /// - [`state`](QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder::state)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId {
            attempt_id: self.attempt_id.ok_or_else(|| BuildError::missing_field("attempt_id"))?,
            ci: self.ci,
            evidence_request_id: self.evidence_request_id,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
