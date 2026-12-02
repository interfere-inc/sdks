pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperation {
        ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationZero(ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationZero),

        ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne(ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne),

        ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationArguments(ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationArguments),

        ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri(ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri),
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperation {
    pub fn is_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_zero(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationZero(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_one(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_arguments(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationArguments(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_uri(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri(_))
    }


    pub fn as_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_zero(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationZero> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_zero(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationZero> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_one(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_one(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_arguments(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationArguments> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationArguments(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_arguments(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationArguments> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationArguments(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_uri(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_connection_revision_operation_uri(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationArguments(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUri(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
