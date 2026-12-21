pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublication {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublication {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_publication_basis(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_publication_reason(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_publication_basis(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_publication_basis(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_publication_reason(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_publication_reason(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
