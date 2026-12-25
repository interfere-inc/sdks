pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItem {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub explanation: String,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItemBuilder {
    path: Option<String>,
    explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItemBuilder::path)
    /// - [`explanation`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItemBuilder::explanation)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersDeclinedItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            explanation: self.explanation.ok_or_else(|| BuildError::missing_field("explanation"))?,
        })
    }
}
