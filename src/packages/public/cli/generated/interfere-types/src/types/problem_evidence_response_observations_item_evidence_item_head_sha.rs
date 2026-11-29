pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha {
    pub kind: ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaKind,
    #[serde(rename = "repositoryDatasourceId")]
    #[serde(default)]
    pub repository_datasource_id: String,
    #[serde(default)]
    pub number: i64,
    pub state: ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaState,
    #[serde(rename = "headSha")]
    #[serde(default)]
    pub head_sha: String,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha {
    pub fn builder() -> ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder {
        <ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder {
    kind: Option<ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaKind>,
    repository_datasource_id: Option<String>,
    number: Option<i64>,
    state: Option<ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaState>,
    head_sha: Option<String>,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder {
    pub fn kind(mut self, value: ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn repository_datasource_id(mut self, value: impl Into<String>) -> Self {
        self.repository_datasource_id = Some(value.into());
        self
    }

    pub fn number(mut self, value: i64) -> Self {
        self.number = Some(value);
        self
    }

    pub fn state(mut self, value: ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder::kind)
    /// - [`repository_datasource_id`](ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder::repository_datasource_id)
    /// - [`number`](ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder::number)
    /// - [`state`](ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder::state)
    /// - [`head_sha`](ProblemEvidenceResponseObservationsItemEvidenceItemHeadShaBuilder::head_sha)
    pub fn build(self) -> Result<ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha, BuildError> {
        Ok(ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            repository_datasource_id: self.repository_datasource_id.ok_or_else(|| BuildError::missing_field("repository_datasource_id"))?,
            number: self.number.ok_or_else(|| BuildError::missing_field("number"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            head_sha: self.head_sha.ok_or_else(|| BuildError::missing_field("head_sha"))?,
        })
    }
}
