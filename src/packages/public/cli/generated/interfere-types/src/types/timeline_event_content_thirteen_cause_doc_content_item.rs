pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentThirteenCauseDocContentItem {
        TimelineEventContentThirteenCauseDocContentItemZero(TimelineEventContentThirteenCauseDocContentItemZero),

        TimelineEventContentThirteenCauseDocContentItemOne(TimelineEventContentThirteenCauseDocContentItemOne),

        TimelineEventContentThirteenCauseDocContentItemType(TimelineEventContentThirteenCauseDocContentItemType),
}

impl TimelineEventContentThirteenCauseDocContentItem {
    pub fn is_timeline_event_content_thirteen_cause_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenCauseDocContentItemZero(_))
    }

    pub fn is_timeline_event_content_thirteen_cause_doc_content_item_one(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenCauseDocContentItemOne(_))
    }

    pub fn is_timeline_event_content_thirteen_cause_doc_content_item_type(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenCauseDocContentItemType(_))
    }


    pub fn as_timeline_event_content_thirteen_cause_doc_content_item_zero(&self) -> Option<&TimelineEventContentThirteenCauseDocContentItemZero> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_cause_doc_content_item_zero(self) -> Option<TimelineEventContentThirteenCauseDocContentItemZero> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_cause_doc_content_item_one(&self) -> Option<&TimelineEventContentThirteenCauseDocContentItemOne> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_cause_doc_content_item_one(self) -> Option<TimelineEventContentThirteenCauseDocContentItemOne> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_cause_doc_content_item_type(&self) -> Option<&TimelineEventContentThirteenCauseDocContentItemType> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_cause_doc_content_item_type(self) -> Option<TimelineEventContentThirteenCauseDocContentItemType> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for TimelineEventContentThirteenCauseDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimelineEventContentThirteenCauseDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenCauseDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenCauseDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
