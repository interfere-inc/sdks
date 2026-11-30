pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum ProblemEvidenceResponseObservationsItemEvidenceItem {
        ProblemEvidenceResponseObservationsItemEvidenceItemSourceFrame(ProblemEvidenceResponseObservationsItemEvidenceItemSourceFrame),

        ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevision(ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevision),

        ProblemEvidenceResponseObservationsItemEvidenceItemId(ProblemEvidenceResponseObservationsItemEvidenceItemId),

        ProblemEvidenceResponseObservationsItemEvidenceItemThree(ProblemEvidenceResponseObservationsItemEvidenceItemThree),

        ProblemEvidenceResponseObservationsItemEvidenceItemEndLine(ProblemEvidenceResponseObservationsItemEvidenceItemEndLine),

        ProblemEvidenceResponseObservationsItemEvidenceItemReleaseId(ProblemEvidenceResponseObservationsItemEvidenceItemReleaseId),

        ProblemEvidenceResponseObservationsItemEvidenceItemSix(ProblemEvidenceResponseObservationsItemEvidenceItemSix),

        ProblemEvidenceResponseObservationsItemEvidenceItemSeven(ProblemEvidenceResponseObservationsItemEvidenceItemSeven),

        ProblemEvidenceResponseObservationsItemEvidenceItemAffectedUsers(ProblemEvidenceResponseObservationsItemEvidenceItemAffectedUsers),

        ProblemEvidenceResponseObservationsItemEvidenceItemAfterEventCount(ProblemEvidenceResponseObservationsItemEvidenceItemAfterEventCount),

        ProblemEvidenceResponseObservationsItemEvidenceItemRecordCount(ProblemEvidenceResponseObservationsItemEvidenceItemRecordCount),

        ProblemEvidenceResponseObservationsItemEvidenceItemEvidenceDigest(ProblemEvidenceResponseObservationsItemEvidenceItemEvidenceDigest),

        ProblemEvidenceResponseObservationsItemEvidenceItemTwelve(ProblemEvidenceResponseObservationsItemEvidenceItemTwelve),

        ProblemEvidenceResponseObservationsItemEvidenceItemLimit(ProblemEvidenceResponseObservationsItemEvidenceItemLimit),

        ProblemEvidenceResponseObservationsItemEvidenceItemContentDigest(ProblemEvidenceResponseObservationsItemEvidenceItemContentDigest),

        ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha(ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha),

        ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest(ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest),
}

impl ProblemEvidenceResponseObservationsItemEvidenceItem {
    pub fn is_problem_evidence_response_observations_item_evidence_item_source_frame(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemSourceFrame(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_connection_revision(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevision(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_id(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemId(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_three(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemThree(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_end_line(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLine(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_release_id(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemReleaseId(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_six(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemSix(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_seven(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemSeven(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_affected_users(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemAffectedUsers(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_after_event_count(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemAfterEventCount(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_record_count(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemRecordCount(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_evidence_digest(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemEvidenceDigest(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_twelve(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemTwelve(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_limit(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemLimit(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_content_digest(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemContentDigest(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_head_sha(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha(_))
    }

    pub fn is_problem_evidence_response_observations_item_evidence_item_events_digest(&self) -> bool {
        matches!(self, Self::ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest(_))
    }


    pub fn as_problem_evidence_response_observations_item_evidence_item_source_frame(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemSourceFrame> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemSourceFrame(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_source_frame(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemSourceFrame> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemSourceFrame(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_connection_revision(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevision> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevision(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_connection_revision(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevision> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevision(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_id(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemId> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_id(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemId> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_three(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemThree> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_three(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemThree> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_end_line(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemEndLine> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLine(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_end_line(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemEndLine> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLine(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_release_id(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemReleaseId> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_release_id(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemReleaseId> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_six(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemSix> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemSix(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_six(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemSix> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemSix(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_seven(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemSeven> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemSeven(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_seven(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemSeven> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemSeven(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_affected_users(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemAffectedUsers> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_affected_users(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemAffectedUsers> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_after_event_count(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemAfterEventCount> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemAfterEventCount(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_after_event_count(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemAfterEventCount> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemAfterEventCount(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_record_count(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemRecordCount> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemRecordCount(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_record_count(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemRecordCount> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemRecordCount(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_evidence_digest(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemEvidenceDigest> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEvidenceDigest(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_evidence_digest(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemEvidenceDigest> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEvidenceDigest(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_twelve(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemTwelve> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemTwelve(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_twelve(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemTwelve> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemTwelve(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_limit(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemLimit> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemLimit(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_limit(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemLimit> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemLimit(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_content_digest(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemContentDigest> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemContentDigest(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_content_digest(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemContentDigest> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemContentDigest(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_head_sha(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_head_sha(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_problem_evidence_response_observations_item_evidence_item_events_digest(&self) -> Option<&ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_problem_evidence_response_observations_item_evidence_item_events_digest(self) -> Option<ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest> {
        match self {
                    Self::ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for ProblemEvidenceResponseObservationsItemEvidenceItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemSourceFrame(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevision(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemEndLine(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemReleaseId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemSix(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemSeven(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemAffectedUsers(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemAfterEventCount(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemRecordCount(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemEvidenceDigest(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemTwelve(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemLimit(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemContentDigest(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemHeadSha(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
