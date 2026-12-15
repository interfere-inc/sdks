pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentTwelve {
        TimelineEventContentTwelveFixReleaseId(TimelineEventContentTwelveFixReleaseId),

        TimelineEventContentTwelveCosineScore(TimelineEventContentTwelveCosineScore),
}

impl TimelineEventContentTwelve {
    pub fn is_timeline_event_content_twelve_fix_release_id(&self) -> bool {
        matches!(self, Self::TimelineEventContentTwelveFixReleaseId(_))
    }

    pub fn is_timeline_event_content_twelve_cosine_score(&self) -> bool {
        matches!(self, Self::TimelineEventContentTwelveCosineScore(_))
    }


    pub fn as_timeline_event_content_twelve_fix_release_id(&self) -> Option<&TimelineEventContentTwelveFixReleaseId> {
        match self {
                    Self::TimelineEventContentTwelveFixReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_twelve_fix_release_id(self) -> Option<TimelineEventContentTwelveFixReleaseId> {
        match self {
                    Self::TimelineEventContentTwelveFixReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_twelve_cosine_score(&self) -> Option<&TimelineEventContentTwelveCosineScore> {
        match self {
                    Self::TimelineEventContentTwelveCosineScore(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_twelve_cosine_score(self) -> Option<TimelineEventContentTwelveCosineScore> {
        match self {
                    Self::TimelineEventContentTwelveCosineScore(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for TimelineEventContentTwelve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimelineEventContentTwelveFixReleaseId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentTwelveCosineScore(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
