pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusRequest {
    #[serde(rename = "afterAttemptId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after_attempt_id: Option<String>,
    #[serde(rename = "attemptIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attempt_ids: Option<Vec<String>>,
}

impl WebsiteSdkDraftStatusRequest {
    pub fn builder() -> WebsiteSdkDraftStatusRequestBuilder {
        <WebsiteSdkDraftStatusRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusRequestBuilder {
    after_attempt_id: Option<String>,
    attempt_ids: Option<Vec<String>>,
}

impl WebsiteSdkDraftStatusRequestBuilder {
    pub fn after_attempt_id(mut self, value: impl Into<String>) -> Self {
        self.after_attempt_id = Some(value.into());
        self
    }

    pub fn attempt_ids(mut self, value: Vec<String>) -> Self {
        self.attempt_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusRequest`].
    pub fn build(self) -> Result<WebsiteSdkDraftStatusRequest, BuildError> {
        Ok(WebsiteSdkDraftStatusRequest {
            after_attempt_id: self.after_attempt_id,
            attempt_ids: self.attempt_ids,
        })
    }
}

