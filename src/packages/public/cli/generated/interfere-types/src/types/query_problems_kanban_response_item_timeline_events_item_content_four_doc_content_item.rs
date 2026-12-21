pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItem {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemZero(QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemZero),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne(QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType(QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItem {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemZero(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_one(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_type(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_zero(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_zero(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_one(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_one(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_type(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_four_doc_content_item_type(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
