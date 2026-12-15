pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentThirteenOneDocContentItem {
        TimelineEventContentThirteenOneDocContentItemZero(TimelineEventContentThirteenOneDocContentItemZero),

        TimelineEventContentThirteenOneDocContentItemOne(TimelineEventContentThirteenOneDocContentItemOne),

        TimelineEventContentThirteenOneDocContentItemType(TimelineEventContentThirteenOneDocContentItemType),
}

impl TimelineEventContentThirteenOneDocContentItem {
    pub fn is_timeline_event_content_thirteen_one_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenOneDocContentItemZero(_))
    }

    pub fn is_timeline_event_content_thirteen_one_doc_content_item_one(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenOneDocContentItemOne(_))
    }

    pub fn is_timeline_event_content_thirteen_one_doc_content_item_type(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenOneDocContentItemType(_))
    }


    pub fn as_timeline_event_content_thirteen_one_doc_content_item_zero(&self) -> Option<&TimelineEventContentThirteenOneDocContentItemZero> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_one_doc_content_item_zero(self) -> Option<TimelineEventContentThirteenOneDocContentItemZero> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_one_doc_content_item_one(&self) -> Option<&TimelineEventContentThirteenOneDocContentItemOne> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_one_doc_content_item_one(self) -> Option<TimelineEventContentThirteenOneDocContentItemOne> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_one_doc_content_item_type(&self) -> Option<&TimelineEventContentThirteenOneDocContentItemType> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_one_doc_content_item_type(self) -> Option<TimelineEventContentThirteenOneDocContentItemType> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for TimelineEventContentThirteenOneDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimelineEventContentThirteenOneDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenOneDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenOneDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
