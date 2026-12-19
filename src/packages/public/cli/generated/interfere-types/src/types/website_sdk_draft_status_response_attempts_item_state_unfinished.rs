pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCi>,
    #[serde(rename = "baseDrift")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_drift: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDrift>,
    #[serde(rename = "pullRequest")]
    #[serde(default)]
    pub pull_request: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequest,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unfinished: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItem>>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBuilder {
    ci: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCi>,
    base_drift: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDrift>,
    pull_request: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequest>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedStatus>,
    unfinished: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItem>>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBuilder {
    pub fn ci(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedCi) -> Self {
        self.ci = Some(value);
        self
    }

    pub fn base_drift(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDrift) -> Self {
        self.base_drift = Some(value);
        self
    }

    pub fn pull_request(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedPullRequest) -> Self {
        self.pull_request = Some(value);
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn unfinished(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedUnfinishedItem>) -> Self {
        self.unfinished = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pull_request`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBuilder::pull_request)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished {
            ci: self.ci,
            base_drift: self.base_drift,
            pull_request: self.pull_request.ok_or_else(|| BuildError::missing_field("pull_request"))?,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            unfinished: self.unfinished,
        })
    }
}
