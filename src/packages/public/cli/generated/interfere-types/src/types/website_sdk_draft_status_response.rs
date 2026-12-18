pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponse {
    #[serde(default)]
    pub attempts: Vec<WebsiteSdkDraftStatusResponseAttemptsItem>,
    #[serde(rename = "nextAfterAttemptId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_after_attempt_id: Option<String>,
}

impl WebsiteSdkDraftStatusResponse {
    pub fn builder() -> WebsiteSdkDraftStatusResponseBuilder {
        <WebsiteSdkDraftStatusResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseBuilder {
    attempts: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItem>>,
    next_after_attempt_id: Option<String>,
}

impl WebsiteSdkDraftStatusResponseBuilder {
    pub fn attempts(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItem>) -> Self {
        self.attempts = Some(value);
        self
    }

    pub fn next_after_attempt_id(mut self, value: impl Into<String>) -> Self {
        self.next_after_attempt_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempts`](WebsiteSdkDraftStatusResponseBuilder::attempts)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponse, BuildError> {
        Ok(WebsiteSdkDraftStatusResponse {
            attempts: self.attempts.ok_or_else(|| BuildError::missing_field("attempts"))?,
            next_after_attempt_id: self.next_after_attempt_id,
        })
    }
}
