pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItem {
    #[serde(default)]
    pub path: String,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemBuilder {
    path: Option<String>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemReason>,
    explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemBuilder::path)
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItemBuilder::reason)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            explanation: self.explanation,
        })
    }
}
