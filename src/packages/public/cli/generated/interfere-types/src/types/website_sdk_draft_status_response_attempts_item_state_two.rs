pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTwo {
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateTwoStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTwo {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateTwoBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTwoBuilder {
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTwoStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTwoBuilder {
    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateTwoStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateTwoBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateTwo, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateTwo {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
