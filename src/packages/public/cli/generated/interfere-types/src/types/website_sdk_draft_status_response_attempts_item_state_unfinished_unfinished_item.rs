pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItem {
    #[serde(default)]
    pub folders: Vec<String>,
    pub language: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemLanguage,
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemReason,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemBuilder {
    folders: Option<Vec<String>>,
    language: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemLanguage>,
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemReason>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemBuilder {
    pub fn folders(mut self, value: Vec<String>) -> Self {
        self.folders = Some(value);
        self
    }

    pub fn language(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemLanguage) -> Self {
        self.language = Some(value);
        self
    }

    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemReason) -> Self {
        self.reason = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`folders`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemBuilder::folders)
    /// - [`language`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemBuilder::language)
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItemBuilder::reason)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItem {
            folders: self.folders.ok_or_else(|| BuildError::missing_field("folders"))?,
            language: self.language.ok_or_else(|| BuildError::missing_field("language"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
