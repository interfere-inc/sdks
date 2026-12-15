pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentThirteenCauseDocContentItemZeroContentItem {
        TimelineEventContentThirteenCauseDocContentItemZeroContentItemMarks(TimelineEventContentThirteenCauseDocContentItemZeroContentItemMarks),

        TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree(TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree),

        TimelineEventContentThirteenCauseDocContentItemZeroContentItemNine(TimelineEventContentThirteenCauseDocContentItemZeroContentItemNine),
}

impl TimelineEventContentThirteenCauseDocContentItemZeroContentItem {
    pub fn is_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_marks(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemMarks(_))
    }

    pub fn is_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_three(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree(_))
    }

    pub fn is_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_nine(&self) -> bool {
        matches!(self, Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemNine(_))
    }


    pub fn as_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_marks(&self) -> Option<&TimelineEventContentThirteenCauseDocContentItemZeroContentItemMarks> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemMarks(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_marks(self) -> Option<TimelineEventContentThirteenCauseDocContentItemZeroContentItemMarks> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemMarks(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_three(&self) -> Option<&TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_three(self) -> Option<TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_nine(&self) -> Option<&TimelineEventContentThirteenCauseDocContentItemZeroContentItemNine> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemNine(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_thirteen_cause_doc_content_item_zero_content_item_nine(self) -> Option<TimelineEventContentThirteenCauseDocContentItemZeroContentItemNine> {
        match self {
                    Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemNine(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for TimelineEventContentThirteenCauseDocContentItemZeroContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemMarks(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentThirteenCauseDocContentItemZeroContentItemNine(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
