pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentEleven {
        StringToValueMap(HashMap<String, serde_json::Value>),

        TimelineEventContentElevenConfirmationId(TimelineEventContentElevenConfirmationId),

        TimelineEventContentElevenAffectedUsers(TimelineEventContentElevenAffectedUsers),
}

impl TimelineEventContentEleven {
    pub fn is_string_to_value_map(&self) -> bool {
        matches!(self, Self::StringToValueMap(_))
    }

    pub fn is_timeline_event_content_eleven_confirmation_id(&self) -> bool {
        matches!(self, Self::TimelineEventContentElevenConfirmationId(_))
    }

    pub fn is_timeline_event_content_eleven_affected_users(&self) -> bool {
        matches!(self, Self::TimelineEventContentElevenAffectedUsers(_))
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

    pub fn as_timeline_event_content_eleven_confirmation_id(&self) -> Option<&TimelineEventContentElevenConfirmationId> {
        match self {
                    Self::TimelineEventContentElevenConfirmationId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_eleven_confirmation_id(self) -> Option<TimelineEventContentElevenConfirmationId> {
        match self {
                    Self::TimelineEventContentElevenConfirmationId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_eleven_affected_users(&self) -> Option<&TimelineEventContentElevenAffectedUsers> {
        match self {
                    Self::TimelineEventContentElevenAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_eleven_affected_users(self) -> Option<TimelineEventContentElevenAffectedUsers> {
        match self {
                    Self::TimelineEventContentElevenAffectedUsers(value) => Some(value),
                    _ => None,
                }
    }
}
