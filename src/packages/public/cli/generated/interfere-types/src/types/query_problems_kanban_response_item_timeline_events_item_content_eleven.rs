pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven {
        StringToValueMap(HashMap<String, serde_json::Value>),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenConfirmationId(QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenConfirmationId),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenAffectedUsers(QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenAffectedUsers),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven {
    pub fn is_string_to_value_map(&self) -> bool {
        matches!(self, Self::StringToValueMap(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_eleven_confirmation_id(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenConfirmationId(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_eleven_affected_users(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenAffectedUsers(_))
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

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_eleven_confirmation_id(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenConfirmationId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenConfirmationId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_eleven_confirmation_id(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenConfirmationId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenConfirmationId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_eleven_affected_users(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenAffectedUsers> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_eleven_affected_users(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenAffectedUsers> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentElevenAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }
}
