pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItem {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemZero(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemZero),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemOne(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemOne),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemType(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemType),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItem {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemZero(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_one(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemOne(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_type(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemType(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_zero(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_zero(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_one(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_one(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_type(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one_doc_content_item_type(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
