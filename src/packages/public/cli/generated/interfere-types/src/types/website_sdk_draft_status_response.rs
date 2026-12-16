pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponse {
    #[serde(default)]
    pub attempts: Vec<WebsiteSdkDraftStatusResponseAttemptsItem>,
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
}

impl WebsiteSdkDraftStatusResponseBuilder {
    pub fn attempts(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItem>) -> Self {
        self.attempts = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempts`](WebsiteSdkDraftStatusResponseBuilder::attempts)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponse, BuildError> {
        Ok(WebsiteSdkDraftStatusResponse {
            attempts: self.attempts.ok_or_else(|| BuildError::missing_field("attempts"))?,
        })
    }
}
