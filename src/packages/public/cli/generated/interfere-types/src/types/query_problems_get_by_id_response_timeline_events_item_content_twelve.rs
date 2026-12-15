pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve {
        QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveFixReleaseId(QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveFixReleaseId),

        QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveCosineScore(QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveCosineScore),
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve {
    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_twelve_fix_release_id(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveFixReleaseId(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_twelve_cosine_score(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveCosineScore(_))
    }


    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_twelve_fix_release_id(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveFixReleaseId> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveFixReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_twelve_fix_release_id(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveFixReleaseId> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveFixReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_twelve_cosine_score(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveCosineScore> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveCosineScore(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_twelve_cosine_score(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveCosineScore> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveCosineScore(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveFixReleaseId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelveCosineScore(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
