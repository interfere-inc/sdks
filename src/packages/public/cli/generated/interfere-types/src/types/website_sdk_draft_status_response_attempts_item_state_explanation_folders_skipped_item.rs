pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItem {
    #[serde(default)]
    pub path: String,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemBuilder {
    path: Option<String>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemReason>,
    explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemBuilder::path)
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItemBuilder::reason)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            explanation: self.explanation,
        })
    }
}
