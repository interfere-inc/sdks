pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftCi>,
    #[serde(rename = "baseDrift")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_drift: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBaseDrift>,
    #[serde(rename = "pullRequest")]
    #[serde(default)]
    pub pull_request: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftPullRequest,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedback>,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBuilder {
    ci: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftCi>,
    base_drift: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBaseDrift>,
    pull_request: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftPullRequest>,
    feedback: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedback>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBuilder {
    pub fn ci(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftCi) -> Self {
        self.ci = Some(value);
        self
    }

    pub fn base_drift(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBaseDrift) -> Self {
        self.base_drift = Some(value);
        self
    }

    pub fn pull_request(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftPullRequest) -> Self {
        self.pull_request = Some(value);
        self
    }

    pub fn feedback(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedback) -> Self {
        self.feedback = Some(value);
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pull_request`](WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBuilder::pull_request)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift {
            ci: self.ci,
            base_drift: self.base_drift,
            pull_request: self.pull_request.ok_or_else(|| BuildError::missing_field("pull_request"))?,
            feedback: self.feedback,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
