pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItem {
    #[serde(default)]
    pub folders: Vec<String>,
    pub language: WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemLanguage,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemReason,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemBuilder {
    folders: Option<Vec<String>>,
    language: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemLanguage>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemReason>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemBuilder {
    pub fn folders(mut self, value: Vec<String>) -> Self {
        self.folders = Some(value);
        self
    }

    pub fn language(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemLanguage) -> Self {
        self.language = Some(value);
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`folders`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemBuilder::folders)
    /// - [`language`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemBuilder::language)
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItemBuilder::reason)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItem {
            folders: self.folders.ok_or_else(|| BuildError::missing_field("folders"))?,
            language: self.language.ok_or_else(|| BuildError::missing_field("language"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
