pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEleven {
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateElevenReason,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateElevenStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEleven {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateElevenBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateElevenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateElevenBuilder {
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateElevenReason>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateElevenStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateElevenBuilder {
    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateElevenReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateElevenStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateEleven`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateElevenBuilder::reason)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateElevenBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateEleven, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateEleven {
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
