pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItem {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub explanation: String,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItemBuilder {
    path: Option<String>,
    explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItemBuilder::path)
    /// - [`explanation`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItemBuilder::explanation)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            explanation: self.explanation.ok_or_else(|| BuildError::missing_field("explanation"))?,
        })
    }
}
