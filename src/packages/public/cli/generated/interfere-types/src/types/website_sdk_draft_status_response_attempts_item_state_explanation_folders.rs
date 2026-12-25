pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFolders {
    #[serde(rename = "setUp")]
    #[serde(default)]
    pub set_up: Vec<String>,
    #[serde(default)]
    pub skipped: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub declined: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItem>>,
    #[serde(default)]
    pub unchecked: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unfinished: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItem>>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFolders {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersBuilder {
    set_up: Option<Vec<String>>,
    skipped: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItem>>,
    declined: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItem>>,
    unchecked: Option<i64>,
    unfinished: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItem>>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersBuilder {
    pub fn set_up(mut self, value: Vec<String>) -> Self {
        self.set_up = Some(value);
        self
    }

    pub fn skipped(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersSkippedItem>) -> Self {
        self.skipped = Some(value);
        self
    }

    pub fn declined(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersDeclinedItem>) -> Self {
        self.declined = Some(value);
        self
    }

    pub fn unchecked(mut self, value: i64) -> Self {
        self.unchecked = Some(value);
        self
    }

    pub fn unfinished(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersUnfinishedItem>) -> Self {
        self.unfinished = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFolders`].
    /// This method will fail if any of the following fields are not set:
    /// - [`set_up`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersBuilder::set_up)
    /// - [`skipped`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersBuilder::skipped)
    /// - [`unchecked`](WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFoldersBuilder::unchecked)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFolders, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationFolders {
            set_up: self.set_up.ok_or_else(|| BuildError::missing_field("set_up"))?,
            skipped: self.skipped.ok_or_else(|| BuildError::missing_field("skipped"))?,
            declined: self.declined,
            unchecked: self.unchecked.ok_or_else(|| BuildError::missing_field("unchecked"))?,
            unfinished: self.unfinished,
        })
    }
}
