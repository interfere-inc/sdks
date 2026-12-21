pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItem {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemZero(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemZero),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemOne(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemOne),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItem {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemZero(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_one(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemOne(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_type(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_zero(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_zero(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_one(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_one(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_type(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap_doc_content_item_type(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
