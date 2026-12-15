pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItem {
        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemZero(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemZero),

        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemOne(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemOne),

        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemType(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemType),
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItem {
    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemZero(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_one(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemOne(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_type(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemType(_))
    }


    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_zero(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemZero> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_zero(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemZero> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_one(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemOne> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_one(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemOne> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_type(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemType> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause_doc_content_item_type(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemType> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
