pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNine {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folders: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFolders>,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateNineReason,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateNineStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNine {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateNineBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateNineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineBuilder {
    explanation: Option<String>,
    folders: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFolders>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateNineReason>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateNineStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineBuilder {
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    pub fn folders(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateNineFolders) -> Self {
        self.folders = Some(value);
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateNineReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateNineStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateNine`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineBuilder::reason)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateNine, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateNine {
            explanation: self.explanation,
            folders: self.folders,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
