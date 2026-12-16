pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateStatus {
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateStatusStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateStatus {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateStatusBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateStatusBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateStatusBuilder {
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateStatusStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateStatusBuilder {
    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateStatusStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateStatus`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateStatusBuilder::reason)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateStatusBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateStatus, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateStatus {
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
