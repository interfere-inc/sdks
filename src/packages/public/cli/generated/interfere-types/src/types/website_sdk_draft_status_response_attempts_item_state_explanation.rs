pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folders: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFolders>,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationBuilder {
    explanation: Option<String>,
    folders: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFolders>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationReason>,
    rule: Option<String>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationStatus>,
    step: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationBuilder {
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    pub fn folders(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFolders) -> Self {
        self.folders = Some(value);
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn rule(mut self, value: impl Into<String>) -> Self {
        self.rule = Some(value.into());
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn step(mut self, value: impl Into<String>) -> Self {
        self.step = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationBuilder::reason)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation {
            explanation: self.explanation,
            folders: self.folders,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            rule: self.rule,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            step: self.step,
        })
    }
}
