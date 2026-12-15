pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelve {
        QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveFixReleaseId(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveFixReleaseId),

        QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCosineScore(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCosineScore),
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelve {
    pub fn is_query_problems_previous_accounts_response_item_timeline_events_item_content_twelve_fix_release_id(&self) -> bool {
        matches!(self, Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveFixReleaseId(_))
    }

    pub fn is_query_problems_previous_accounts_response_item_timeline_events_item_content_twelve_cosine_score(&self) -> bool {
        matches!(self, Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCosineScore(_))
    }


    pub fn as_query_problems_previous_accounts_response_item_timeline_events_item_content_twelve_fix_release_id(&self) -> Option<&QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveFixReleaseId> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveFixReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_previous_accounts_response_item_timeline_events_item_content_twelve_fix_release_id(self) -> Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveFixReleaseId> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveFixReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_previous_accounts_response_item_timeline_events_item_content_twelve_cosine_score(&self) -> Option<&QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCosineScore> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCosineScore(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_previous_accounts_response_item_timeline_events_item_content_twelve_cosine_score(self) -> Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCosineScore> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCosineScore(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveFixReleaseId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCosineScore(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
