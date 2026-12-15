pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentThirteen {
        TimelineEventContentThirteenCause(TimelineEventContentThirteenCause),

        TimelineEventContentThirteenOne(TimelineEventContentThirteenOne),
}

impl TimelineEventContentThirteen {
    pub fn is_timeline_event_content_thirteen_cause(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenCause(_))
    }

    pub fn is_timeline_event_content_thirteen_one(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenOne(_))
    }


    pub fn as_timeline_event_content_thirteen_cause(&self) -> Option<&TimelineEventContentThirteenCause> {
        match self {
                    Self::TimelineEventContentThirteenCause(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_cause(self) -> Option<TimelineEventContentThirteenCause> {
        match self {
                    Self::TimelineEventContentThirteenCause(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_one(&self) -> Option<&TimelineEventContentThirteenOne> {
        match self {
                    Self::TimelineEventContentThirteenOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_one(self) -> Option<TimelineEventContentThirteenOne> {
        match self {
                    Self::TimelineEventContentThirteenOne(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for TimelineEventContentThirteen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimelineEventContentThirteenCause(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
