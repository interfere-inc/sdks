pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItem {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub explanation: String,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItemBuilder {
    path: Option<String>,
    explanation: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItemBuilder::path)
    /// - [`explanation`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItemBuilder::explanation)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            explanation: self.explanation.ok_or_else(|| BuildError::missing_field("explanation"))?,
        })
    }
}
