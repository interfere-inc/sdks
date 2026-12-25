pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineFolders {
    #[serde(rename = "setUp")]
    #[serde(default)]
    pub set_up: Vec<String>,
    #[serde(default)]
    pub skipped: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declined: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItem>>,
    #[serde(default)]
    pub unchecked: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unfinished: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItem>>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineFolders {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersBuilder {
    set_up: Option<Vec<String>>,
    skipped: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItem>>,
    declined: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItem>>,
    unchecked: Option<i64>,
    unfinished: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItem>>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersBuilder {
    pub fn set_up(mut self, value: Vec<String>) -> Self {
        self.set_up = Some(value);
        self
    }

    pub fn skipped(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersSkippedItem>) -> Self {
        self.skipped = Some(value);
        self
    }

    pub fn declined(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersDeclinedItem>) -> Self {
        self.declined = Some(value);
        self
    }

    pub fn unchecked(mut self, value: i64) -> Self {
        self.unchecked = Some(value);
        self
    }

    pub fn unfinished(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersUnfinishedItem>) -> Self {
        self.unfinished = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateNineFolders`].
    /// This method will fail if any of the following fields are not set:
    /// - [`set_up`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersBuilder::set_up)
    /// - [`skipped`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersBuilder::skipped)
    /// - [`unchecked`](WebsiteSdkDraftStatusResponseAttemptsItemStateNineFoldersBuilder::unchecked)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateNineFolders, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateNineFolders {
            set_up: self.set_up.ok_or_else(|| BuildError::missing_field("set_up"))?,
            skipped: self.skipped.ok_or_else(|| BuildError::missing_field("skipped"))?,
            declined: self.declined,
            unchecked: self.unchecked.ok_or_else(|| BuildError::missing_field("unchecked"))?,
            unfinished: self.unfinished,
        })
    }
}
