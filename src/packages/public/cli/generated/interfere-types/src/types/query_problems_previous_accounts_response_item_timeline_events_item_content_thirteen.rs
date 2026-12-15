pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteen {
        QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause),

        QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenOne(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenOne),
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteen {
    pub fn is_query_problems_previous_accounts_response_item_timeline_events_item_content_thirteen_cause(&self) -> bool {
        matches!(self, Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause(_))
    }

    pub fn is_query_problems_previous_accounts_response_item_timeline_events_item_content_thirteen_one(&self) -> bool {
        matches!(self, Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenOne(_))
    }


    pub fn as_query_problems_previous_accounts_response_item_timeline_events_item_content_thirteen_cause(&self) -> Option<&QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_previous_accounts_response_item_timeline_events_item_content_thirteen_cause(self) -> Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_previous_accounts_response_item_timeline_events_item_content_thirteen_one(&self) -> Option<&QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenOne> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_previous_accounts_response_item_timeline_events_item_content_thirteen_one(self) -> Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenOne> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenOne(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
