pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ci: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceCi>,
    #[serde(rename = "baseDrift")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_drift: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDrift>,
    #[serde(rename = "pullRequest")]
    #[serde(default)]
    pub pull_request: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidencePullRequest,
    pub evidence: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceEvidence,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedback>,
    #[serde(rename = "mergeCommit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merge_commit: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommit>,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBuilder {
    ci: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceCi>,
    base_drift: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDrift>,
    pull_request: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidencePullRequest>,
    evidence: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceEvidence>,
    feedback: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedback>,
    merge_commit: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommit>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBuilder {
    pub fn ci(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceCi) -> Self {
        self.ci = Some(value);
        self
    }

    pub fn base_drift(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDrift) -> Self {
        self.base_drift = Some(value);
        self
    }

    pub fn pull_request(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidencePullRequest) -> Self {
        self.pull_request = Some(value);
        self
    }

    pub fn evidence(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceEvidence) -> Self {
        self.evidence = Some(value);
        self
    }

    pub fn feedback(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedback) -> Self {
        self.feedback = Some(value);
        self
    }

    pub fn merge_commit(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommit) -> Self {
        self.merge_commit = Some(value);
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence`].
    /// This method will fail if any of the following fields are not set:
    /// - [`pull_request`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBuilder::pull_request)
    /// - [`evidence`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBuilder::evidence)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence {
            ci: self.ci,
            base_drift: self.base_drift,
            pull_request: self.pull_request.ok_or_else(|| BuildError::missing_field("pull_request"))?,
            evidence: self.evidence.ok_or_else(|| BuildError::missing_field("evidence"))?,
            feedback: self.feedback,
            merge_commit: self.merge_commit,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
