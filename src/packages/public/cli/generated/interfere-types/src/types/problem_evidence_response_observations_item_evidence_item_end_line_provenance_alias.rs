pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias {
    pub kind: ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasKind,
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub integrity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patch: Option<String>,
    #[serde(rename = "patchHash")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub patch_hash: Option<String>,
    #[serde(default)]
    pub lockfile: ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfile,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias {
    pub fn builder() -> ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder {
        <ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder {
    kind: Option<ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasKind>,
    name: Option<String>,
    alias: Option<String>,
    version: Option<String>,
    integrity: Option<String>,
    patch: Option<String>,
    patch_hash: Option<String>,
    lockfile: Option<ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfile>,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder {
    pub fn kind(mut self, value: ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn alias(mut self, value: impl Into<String>) -> Self {
        self.alias = Some(value.into());
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn integrity(mut self, value: impl Into<String>) -> Self {
        self.integrity = Some(value.into());
        self
    }

    pub fn patch(mut self, value: impl Into<String>) -> Self {
        self.patch = Some(value.into());
        self
    }

    pub fn patch_hash(mut self, value: impl Into<String>) -> Self {
        self.patch_hash = Some(value.into());
        self
    }

    pub fn lockfile(mut self, value: ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasLockfile) -> Self {
        self.lockfile = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder::kind)
    /// - [`name`](ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder::name)
    /// - [`version`](ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder::version)
    /// - [`integrity`](ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder::integrity)
    /// - [`lockfile`](ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasBuilder::lockfile)
    pub fn build(self) -> Result<ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias, BuildError> {
        Ok(ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            alias: self.alias,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
            integrity: self.integrity.ok_or_else(|| BuildError::missing_field("integrity"))?,
            patch: self.patch,
            patch_hash: self.patch_hash,
            lockfile: self.lockfile.ok_or_else(|| BuildError::missing_field("lockfile"))?,
        })
    }
}
