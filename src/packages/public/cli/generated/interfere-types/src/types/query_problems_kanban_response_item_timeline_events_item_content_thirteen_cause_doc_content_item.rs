pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItem {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemZero(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemZero),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemOne(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemOne),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemType(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemType),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItem {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemZero(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_one(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemOne(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_type(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemType(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_zero(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_zero(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_one(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_one(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_type(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause_doc_content_item_type(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
