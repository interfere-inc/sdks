pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfile {
    #[serde(rename = "datasourceId")]
    #[serde(default)]
    pub datasource_id: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub r#ref: String,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfile {
    pub fn builder() -> ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfileBuilder {
        <ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfileBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfileBuilder {
    datasource_id: Option<String>,
    path: Option<String>,
    r#ref: Option<String>,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfileBuilder {
    pub fn datasource_id(mut self, value: impl Into<String>) -> Self {
        self.datasource_id = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn r#ref(mut self, value: impl Into<String>) -> Self {
        self.r#ref = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfile`].
    /// This method will fail if any of the following fields are not set:
    /// - [`datasource_id`](ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfileBuilder::datasource_id)
    /// - [`path`](ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfileBuilder::path)
    /// - [`r#ref`](ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfileBuilder::r#ref)
    pub fn build(self) -> Result<ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfile, BuildError> {
        Ok(ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfile {
            datasource_id: self.datasource_id.ok_or_else(|| BuildError::missing_field("datasource_id"))?,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            r#ref: self.r#ref.ok_or_else(|| BuildError::missing_field("r#ref"))?,
        })
    }
}
