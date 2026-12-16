pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItem {
    #[serde(default)]
    pub folders: Vec<String>,
    pub language: WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemLanguage,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemReason,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemBuilder {
    folders: Option<Vec<String>>,
    language: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemLanguage>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemReason>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemBuilder {
    pub fn folders(mut self, value: Vec<String>) -> Self {
        self.folders = Some(value);
        self
    }

    pub fn language(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemLanguage) -> Self {
        self.language = Some(value);
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`folders`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemBuilder::folders)
    /// - [`language`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemBuilder::language)
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItemBuilder::reason)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateTenFoldersUnfinishedItem {
            folders: self.folders.ok_or_else(|| BuildError::missing_field("folders"))?,
            language: self.language.ok_or_else(|| BuildError::missing_field("language"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
