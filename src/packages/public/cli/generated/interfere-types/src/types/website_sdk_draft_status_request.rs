pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusRequest {
    #[serde(rename = "attemptIds")]
    #[serde(default)]
    pub attempt_ids: Vec<String>,
}

impl WebsiteSdkDraftStatusRequest {
    pub fn builder() -> WebsiteSdkDraftStatusRequestBuilder {
        <WebsiteSdkDraftStatusRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusRequestBuilder {
    attempt_ids: Option<Vec<String>>,
}

impl WebsiteSdkDraftStatusRequestBuilder {
    pub fn attempt_ids(mut self, value: Vec<String>) -> Self {
        self.attempt_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempt_ids`](WebsiteSdkDraftStatusRequestBuilder::attempt_ids)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusRequest, BuildError> {
        Ok(WebsiteSdkDraftStatusRequest {
            attempt_ids: self.attempt_ids.ok_or_else(|| BuildError::missing_field("attempt_ids"))?,
        })
    }
}

