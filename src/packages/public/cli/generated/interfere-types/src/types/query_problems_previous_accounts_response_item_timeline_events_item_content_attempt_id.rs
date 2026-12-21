pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptId {
    #[serde(rename = "attemptId")]
    #[serde(default)]
    pub attempt_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCi>,
    #[serde(rename = "evidenceRequestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_request_id: Option<String>,
    pub state: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdState,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptId {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdBuilder {
    attempt_id: Option<String>,
    ci: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCi>,
    evidence_request_id: Option<String>,
    state: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdState>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdBuilder {
    pub fn attempt_id(mut self, value: impl Into<String>) -> Self {
        self.attempt_id = Some(value.into());
        self
    }

    pub fn ci(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdCi) -> Self {
        self.ci = Some(value);
        self
    }

    pub fn evidence_request_id(mut self, value: impl Into<String>) -> Self {
        self.evidence_request_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempt_id`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdBuilder::attempt_id)
    /// - [`state`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptIdBuilder::state)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptId, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentAttemptId {
            attempt_id: self.attempt_id.ok_or_else(|| BuildError::missing_field("attempt_id"))?,
            ci: self.ci,
            evidence_request_id: self.evidence_request_id,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
