pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProblemSourceResponse {
    /// Whether the build history is partial because a build or service limit was reached
    #[serde(skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
    pub ownership: ProblemSourceResponseOwnership,
    /// The repository linked to the failing code; null when none is linked
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository: Option<ProblemSourceResponseRepository>,
    /// Every repository linked to a service this Problem spans, the Problem's primary service first; a Problem on several services lists each one's repository
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repositories: Option<Vec<ProblemSourceResponseRepositoriesItem>>,
    /// Commit of the newest captured occurrence: the service.version a server reported, or the release a browser bundle shipped in
    #[serde(rename = "failingCommit")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failing_commit: Option<String>,
    #[serde(rename = "failingCommitUnavailable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failing_commit_unavailable: Option<ProblemSourceResponseFailingCommitUnavailable>,
    /// Build history, oldest first. For server services: the newest 200 service.version entries seen in the Problem's history window, firstSeenAt being when each began serving; overlapping builds served at once. For a browser app: later releases, firstSeenAt being the deployment time. Check truncated before treating this as complete history.
    #[serde(default)]
    pub builds: Vec<ProblemSourceResponseBuildsItem>,
}

impl ProblemSourceResponse {
    pub fn builder() -> ProblemSourceResponseBuilder {
        <ProblemSourceResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemSourceResponseBuilder {
    truncated: Option<bool>,
    ownership: Option<ProblemSourceResponseOwnership>,
    repository: Option<ProblemSourceResponseRepository>,
    repositories: Option<Vec<ProblemSourceResponseRepositoriesItem>>,
    failing_commit: Option<String>,
    failing_commit_unavailable: Option<ProblemSourceResponseFailingCommitUnavailable>,
    builds: Option<Vec<ProblemSourceResponseBuildsItem>>,
}

impl ProblemSourceResponseBuilder {
    pub fn truncated(mut self, value: bool) -> Self {
        self.truncated = Some(value);
        self
    }

    pub fn ownership(mut self, value: ProblemSourceResponseOwnership) -> Self {
        self.ownership = Some(value);
        self
    }

    pub fn repository(mut self, value: ProblemSourceResponseRepository) -> Self {
        self.repository = Some(value);
        self
    }

    pub fn repositories(mut self, value: Vec<ProblemSourceResponseRepositoriesItem>) -> Self {
        self.repositories = Some(value);
        self
    }

    pub fn failing_commit(mut self, value: impl Into<String>) -> Self {
        self.failing_commit = Some(value.into());
        self
    }

    pub fn failing_commit_unavailable(mut self, value: ProblemSourceResponseFailingCommitUnavailable) -> Self {
        self.failing_commit_unavailable = Some(value);
        self
    }

    pub fn builds(mut self, value: Vec<ProblemSourceResponseBuildsItem>) -> Self {
        self.builds = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProblemSourceResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ownership`](ProblemSourceResponseBuilder::ownership)
    /// - [`builds`](ProblemSourceResponseBuilder::builds)
    pub fn build(self) -> Result<ProblemSourceResponse, BuildError> {
        Ok(ProblemSourceResponse {
            truncated: self.truncated,
            ownership: self.ownership.ok_or_else(|| BuildError::missing_field("ownership"))?,
            repository: self.repository,
            repositories: self.repositories,
            failing_commit: self.failing_commit,
            failing_commit_unavailable: self.failing_commit_unavailable,
            builds: self.builds.ok_or_else(|| BuildError::missing_field("builds"))?,
        })
    }
}
