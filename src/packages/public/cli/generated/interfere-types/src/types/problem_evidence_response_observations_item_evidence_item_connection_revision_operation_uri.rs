pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri {
    pub kind: ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriKind,
    #[serde(default)]
    pub uri: String,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri {
    pub fn builder() -> ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriBuilder {
        <ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriBuilder {
    kind: Option<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriKind>,
    uri: Option<String>,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriBuilder {
    pub fn kind(mut self, value: ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn uri(mut self, value: impl Into<String>) -> Self {
        self.uri = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriBuilder::kind)
    /// - [`uri`](ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriBuilder::uri)
    pub fn build(self) -> Result<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri, BuildError> {
        Ok(ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            uri: self.uri.ok_or_else(|| BuildError::missing_field("uri"))?,
        })
    }
}
