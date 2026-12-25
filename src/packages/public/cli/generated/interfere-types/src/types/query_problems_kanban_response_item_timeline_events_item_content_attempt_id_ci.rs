pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCi {
    pub state: QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiState,
    #[serde(default)]
    pub round: i64,
    #[serde(rename = "ownHeads")]
    #[serde(default)]
    pub own_heads: Vec<String>,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "startedAt")]
    #[serde(default)]
    pub started_at: i64,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "headStartedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_started_at: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failing: Option<Vec<String>>,
    #[serde(rename = "requiredCheckDigests")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_check_digests: Option<Vec<String>>,
    #[serde(rename = "lastDigest")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_digest: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiReason>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCi {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiBuilder {
    state: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiState>,
    round: Option<i64>,
    own_heads: Option<Vec<String>>,
    started_at: Option<i64>,
    head_started_at: Option<i64>,
    failing: Option<Vec<String>>,
    required_check_digests: Option<Vec<String>>,
    last_digest: Option<String>,
    explanation: Option<String>,
    reason: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiReason>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiBuilder {
    pub fn state(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn round(mut self, value: i64) -> Self {
        self.round = Some(value);
        self
    }

    pub fn own_heads(mut self, value: Vec<String>) -> Self {
        self.own_heads = Some(value);
        self
    }

    pub fn started_at(mut self, value: i64) -> Self {
        self.started_at = Some(value);
        self
    }

    pub fn head_started_at(mut self, value: i64) -> Self {
        self.head_started_at = Some(value);
        self
    }

    pub fn failing(mut self, value: Vec<String>) -> Self {
        self.failing = Some(value);
        self
    }

    pub fn required_check_digests(mut self, value: Vec<String>) -> Self {
        self.required_check_digests = Some(value);
        self
    }

    pub fn last_digest(mut self, value: impl Into<String>) -> Self {
        self.last_digest = Some(value.into());
        self
    }

    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    pub fn reason(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCi`].
    /// This method will fail if any of the following fields are not set:
    /// - [`state`](QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiBuilder::state)
    /// - [`round`](QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiBuilder::round)
    /// - [`own_heads`](QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiBuilder::own_heads)
    /// - [`started_at`](QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCiBuilder::started_at)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCi, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptIdCi {
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            round: self.round.ok_or_else(|| BuildError::missing_field("round"))?,
            own_heads: self.own_heads.ok_or_else(|| BuildError::missing_field("own_heads"))?,
            started_at: self.started_at.ok_or_else(|| BuildError::missing_field("started_at"))?,
            head_started_at: self.head_started_at,
            failing: self.failing,
            required_check_digests: self.required_check_digests,
            last_digest: self.last_digest,
            explanation: self.explanation,
            reason: self.reason,
        })
    }
}
