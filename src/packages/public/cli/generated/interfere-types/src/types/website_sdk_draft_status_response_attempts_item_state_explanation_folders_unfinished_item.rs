pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItem {
    #[serde(default)]
    pub folders: Vec<String>,
    pub language: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemLanguage,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemReason,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemBuilder {
    folders: Option<Vec<String>>,
    language: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemLanguage>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemReason>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemBuilder {
    pub fn folders(mut self, value: Vec<String>) -> Self {
        self.folders = Some(value);
        self
    }

    pub fn language(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemLanguage) -> Self {
        self.language = Some(value);
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`folders`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemBuilder::folders)
    /// - [`language`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemBuilder::language)
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItemBuilder::reason)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItem {
            folders: self.folders.ok_or_else(|| BuildError::missing_field("folders"))?,
            language: self.language.ok_or_else(|| BuildError::missing_field("language"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
