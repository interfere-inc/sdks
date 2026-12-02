pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne {
    pub kind: ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne {
    pub fn builder() -> ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneBuilder {
        <ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneBuilder {
    kind: Option<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneKind>,
    cursor: Option<String>,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneBuilder {
    pub fn kind(mut self, value: ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneBuilder::kind)
    pub fn build(self) -> Result<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne, BuildError> {
        Ok(ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            cursor: self.cursor,
        })
    }
}
