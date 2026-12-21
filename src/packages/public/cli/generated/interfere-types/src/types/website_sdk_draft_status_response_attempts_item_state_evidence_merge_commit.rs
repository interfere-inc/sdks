pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommit {
    #[serde(default)]
    pub sha: String,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "mergedAt")]
    #[serde(default)]
    pub merged_at: i64,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommit {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommitBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommitBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommitBuilder {
    sha: Option<String>,
    merged_at: Option<i64>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommitBuilder {
    pub fn sha(mut self, value: impl Into<String>) -> Self {
        self.sha = Some(value.into());
        self
    }

    pub fn merged_at(mut self, value: i64) -> Self {
        self.merged_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommit`].
    /// This method will fail if any of the following fields are not set:
    /// - [`sha`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommitBuilder::sha)
    /// - [`merged_at`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommitBuilder::merged_at)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommit, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceMergeCommit {
            sha: self.sha.ok_or_else(|| BuildError::missing_field("sha"))?,
            merged_at: self.merged_at.ok_or_else(|| BuildError::missing_field("merged_at"))?,
        })
    }
}
