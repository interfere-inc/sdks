pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsGetByIdResponseTimelineEventsItemContentEleven {
        StringToValueMap(HashMap<String, serde_json::Value>),

        QueryProblemsGetByIdResponseTimelineEventsItemContentElevenConfirmationId(QueryProblemsGetByIdResponseTimelineEventsItemContentElevenConfirmationId),

        QueryProblemsGetByIdResponseTimelineEventsItemContentElevenAffectedUsers(QueryProblemsGetByIdResponseTimelineEventsItemContentElevenAffectedUsers),
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentEleven {
    pub fn is_string_to_value_map(&self) -> bool {
        matches!(self, Self::StringToValueMap(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_eleven_confirmation_id(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentElevenConfirmationId(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_eleven_affected_users(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentElevenAffectedUsers(_))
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

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_eleven_confirmation_id(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentElevenConfirmationId> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentElevenConfirmationId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_eleven_confirmation_id(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentElevenConfirmationId> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentElevenConfirmationId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_eleven_affected_users(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentElevenAffectedUsers> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentElevenAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_eleven_affected_users(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentElevenAffectedUsers> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentElevenAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }
}
