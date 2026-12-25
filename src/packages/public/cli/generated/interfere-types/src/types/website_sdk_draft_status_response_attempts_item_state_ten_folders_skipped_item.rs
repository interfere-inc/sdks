pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItem {
    #[serde(default)]
    pub path: String,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemBuilder {
    path: Option<String>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemReason>,
    explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemBuilder::path)
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItemBuilder::reason)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersSkippedItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            explanation: self.explanation,
        })
    }
}
