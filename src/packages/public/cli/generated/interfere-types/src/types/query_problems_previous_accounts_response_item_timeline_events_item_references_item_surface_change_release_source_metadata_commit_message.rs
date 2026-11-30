pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

/// Release source recorded from the commit a service reports as its service.version, when no build plugin or provider declared the release.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<serde_json::Value>,
    #[serde(rename = "commitMessage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit_message: Option<serde_json::Value>,
    #[serde(rename = "commitSha")]
    #[serde(default)]
    pub commit_sha: String,
    pub provider: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageProvider,
    #[serde(rename = "runnerName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub runner_name: Option<serde_json::Value>,
    #[serde(default)]
    pub version: String,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessage {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageBuilder {
    branch: Option<serde_json::Value>,
    commit_message: Option<serde_json::Value>,
    commit_sha: Option<String>,
    provider: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageProvider>,
    runner_name: Option<serde_json::Value>,
    version: Option<String>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageBuilder {
    pub fn branch(mut self, value: serde_json::Value) -> Self {
        self.branch = Some(value);
        self
    }

    pub fn commit_message(mut self, value: serde_json::Value) -> Self {
        self.commit_message = Some(value);
        self
    }

    pub fn commit_sha(mut self, value: impl Into<String>) -> Self {
        self.commit_sha = Some(value.into());
        self
    }

    pub fn provider(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn runner_name(mut self, value: serde_json::Value) -> Self {
        self.runner_name = Some(value);
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessage`].
    /// This method will fail if any of the following fields are not set:
    /// - [`commit_sha`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageBuilder::commit_sha)
    /// - [`provider`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageBuilder::provider)
    /// - [`version`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessageBuilder::version)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessage, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemReferencesItemSurfaceChangeReleaseSourceMetadataCommitMessage {
            branch: self.branch,
            commit_message: self.commit_message,
            commit_sha: self.commit_sha.ok_or_else(|| BuildError::missing_field("commit_sha"))?,
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            runner_name: self.runner_name,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
