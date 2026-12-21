pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimelineEventContentAttemptId {
    #[serde(rename = "attemptId")]
    #[serde(default)]
    pub attempt_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci: Option<TimelineEventContentAttemptIdCi>,
    #[serde(rename = "evidenceRequestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence_request_id: Option<String>,
    pub state: TimelineEventContentAttemptIdState,
}

impl TimelineEventContentAttemptId {
    pub fn builder() -> TimelineEventContentAttemptIdBuilder {
        <TimelineEventContentAttemptIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentAttemptIdBuilder {
    attempt_id: Option<String>,
    ci: Option<TimelineEventContentAttemptIdCi>,
    evidence_request_id: Option<String>,
    state: Option<TimelineEventContentAttemptIdState>,
}

impl TimelineEventContentAttemptIdBuilder {
    pub fn attempt_id(mut self, value: impl Into<String>) -> Self {
        self.attempt_id = Some(value.into());
        self
    }

    pub fn ci(mut self, value: TimelineEventContentAttemptIdCi) -> Self {
        self.ci = Some(value);
        self
    }

    pub fn evidence_request_id(mut self, value: impl Into<String>) -> Self {
        self.evidence_request_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: TimelineEventContentAttemptIdState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentAttemptId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempt_id`](TimelineEventContentAttemptIdBuilder::attempt_id)
    /// - [`state`](TimelineEventContentAttemptIdBuilder::state)
    pub fn build(self) -> Result<TimelineEventContentAttemptId, BuildError> {
        Ok(TimelineEventContentAttemptId {
            attempt_id: self.attempt_id.ok_or_else(|| BuildError::missing_field("attempt_id"))?,
            ci: self.ci,
            evidence_request_id: self.evidence_request_id,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
