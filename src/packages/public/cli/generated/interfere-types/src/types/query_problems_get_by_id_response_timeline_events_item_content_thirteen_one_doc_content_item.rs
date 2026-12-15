pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItem {
        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemZero(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemZero),

        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemOne(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemOne),

        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemType(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemType),
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItem {
    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemZero(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_one(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemOne(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_type(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemType(_))
    }


    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_zero(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemZero> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_zero(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemZero> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_one(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemOne> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_one(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemOne> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_type(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemType> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one_doc_content_item_type(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemType> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
