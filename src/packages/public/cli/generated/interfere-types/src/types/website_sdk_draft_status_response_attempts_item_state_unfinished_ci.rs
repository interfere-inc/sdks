pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCi {
    pub state: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiState,
    #[serde(default)]
    pub round: i64,
    #[serde(rename = "ownHeads")]
    #[serde(default)]
    pub own_heads: Vec<String>,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "startedAt")]
    #[serde(default)]
    pub started_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failing: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiReason>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCi {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiBuilder {
    state: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiState>,
    round: Option<i64>,
    own_heads: Option<Vec<String>>,
    started_at: Option<i64>,
    failing: Option<Vec<String>>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiReason>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiBuilder {
    pub fn state(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiState) -> Self {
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

    pub fn failing(mut self, value: Vec<String>) -> Self {
        self.failing = Some(value);
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCi`].
    /// This method will fail if any of the following fields are not set:
    /// - [`state`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiBuilder::state)
    /// - [`round`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiBuilder::round)
    /// - [`own_heads`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiBuilder::own_heads)
    /// - [`started_at`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCiBuilder::started_at)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCi, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCi {
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            round: self.round.ok_or_else(|| BuildError::missing_field("round"))?,
            own_heads: self.own_heads.ok_or_else(|| BuildError::missing_field("own_heads"))?,
            started_at: self.started_at.ok_or_else(|| BuildError::missing_field("started_at"))?,
            failing: self.failing,
            reason: self.reason,
        })
    }
}
