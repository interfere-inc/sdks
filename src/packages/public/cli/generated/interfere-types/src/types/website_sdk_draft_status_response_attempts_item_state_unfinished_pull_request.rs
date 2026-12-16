pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequest {
    #[serde(rename = "headRef")]
    #[serde(default)]
    pub head_ref: String,
    #[serde(rename = "headSha")]
    #[serde(default)]
    pub head_sha: String,
    #[serde(default)]
    pub number: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub url: String,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequest {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequestBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequestBuilder {
    head_ref: Option<String>,
    head_sha: Option<String>,
    number: Option<i64>,
    title: Option<String>,
    url: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequestBuilder {
    pub fn head_ref(mut self, value: impl Into<String>) -> Self {
        self.head_ref = Some(value.into());
        self
    }

    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    pub fn number(mut self, value: i64) -> Self {
        self.number = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`head_ref`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequestBuilder::head_ref)
    /// - [`head_sha`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequestBuilder::head_sha)
    /// - [`number`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequestBuilder::number)
    /// - [`url`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequestBuilder::url)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequest, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequest {
            head_ref: self.head_ref.ok_or_else(|| BuildError::missing_field("head_ref"))?,
            head_sha: self.head_sha.ok_or_else(|| BuildError::missing_field("head_sha"))?,
            number: self.number.ok_or_else(|| BuildError::missing_field("number"))?,
            title: self.title,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
        })
    }
}
