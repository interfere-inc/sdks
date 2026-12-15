pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen {
        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCause(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCause),

        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne),
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen {
    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCause(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne(_))
    }


    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCause> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCause(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen_cause(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCause> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCause(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen_one(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCause(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
