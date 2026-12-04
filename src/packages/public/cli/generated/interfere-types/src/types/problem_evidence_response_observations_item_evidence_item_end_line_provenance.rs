pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenance {
        ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias(ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias),

        ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceOneOne(ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceOneOne),
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenance {
    pub fn is_problem_evidence_response_observations_item_evidence_item_end_line_provenance_alias(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_end_line_provenance_one_one(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceOneOne(_))
    }


    pub fn as_problem_evidence_response_observations_item_evidence_item_end_line_provenance_alias(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_end_line_provenance_alias(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_end_line_provenance_one_one(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceOneOne> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceOneOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_end_line_provenance_one_one(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceOneOne> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceOneOne(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAlias(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceOneOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
