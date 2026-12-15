pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentEleven {
        StringToValueMap(HashMap<String, serde_json::Value>),

        QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId),

        QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenAffectedUsers(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenAffectedUsers),
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentEleven {
    pub fn is_string_to_value_map(&self) -> bool {
        matches!(self, Self::StringToValueMap(_))
    }

    pub fn is_query_problems_previous_accounts_response_item_timeline_events_item_content_eleven_confirmation_id(&self) -> bool {
        matches!(self, Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId(_))
    }

    pub fn is_query_problems_previous_accounts_response_item_timeline_events_item_content_eleven_affected_users(&self) -> bool {
        matches!(self, Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenAffectedUsers(_))
    }


    pub fn as_string_to_value_map(&self) -> Option<&HashMap<String, serde_json::Value>> {
        match self {
                    Self::StringToValueMap(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string_to_value_map(self) -> Option<HashMap<String, serde_json::Value>> {
        match self {
                    Self::StringToValueMap(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_previous_accounts_response_item_timeline_events_item_content_eleven_confirmation_id(&self) -> Option<&QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_previous_accounts_response_item_timeline_events_item_content_eleven_confirmation_id(self) -> Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_previous_accounts_response_item_timeline_events_item_content_eleven_affected_users(&self) -> Option<&QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenAffectedUsers> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_previous_accounts_response_item_timeline_events_item_content_eleven_affected_users(self) -> Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenAffectedUsers> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }
}
