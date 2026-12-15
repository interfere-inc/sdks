pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentThirteenOneDocContentItemZeroContentItem {
        TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks(TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks),

        TimelineEventContentThirteenOneDocContentItemZeroContentItemThree(TimelineEventContentThirteenOneDocContentItemZeroContentItemThree),

        TimelineEventContentThirteenOneDocContentItemZeroContentItemNine(TimelineEventContentThirteenOneDocContentItemZeroContentItemNine),
}

impl TimelineEventContentThirteenOneDocContentItemZeroContentItem {
    pub fn is_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_marks(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks(_))
    }

    pub fn is_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_three(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemThree(_))
    }

    pub fn is_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_nine(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemNine(_))
    }


    pub fn as_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_marks(&self) -> Option<&TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_marks(self) -> Option<TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_three(&self) -> Option<&TimelineEventContentThirteenOneDocContentItemZeroContentItemThree> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_three(self) -> Option<TimelineEventContentThirteenOneDocContentItemZeroContentItemThree> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_nine(&self) -> Option<&TimelineEventContentThirteenOneDocContentItemZeroContentItemNine> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemNine(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_one_doc_content_item_zero_content_item_nine(self) -> Option<TimelineEventContentThirteenOneDocContentItemZeroContentItemNine> {
        match self {
                    Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemNine(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for TimelineEventContentThirteenOneDocContentItemZeroContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenOneDocContentItemZeroContentItemNine(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
