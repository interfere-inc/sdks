pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTen {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folders: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTenFolders>,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateTenReason,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateTenStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTen {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateTenBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateTenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTenBuilder {
    explanation: Option<String>,
    folders: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTenFolders>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTenReason>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTenStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTenBuilder {
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    pub fn folders(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateTenFolders) -> Self {
        self.folders = Some(value);
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateTenReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateTenStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateTen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenBuilder::reason)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateTen, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateTen {
            explanation: self.explanation,
            folders: self.folders,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
