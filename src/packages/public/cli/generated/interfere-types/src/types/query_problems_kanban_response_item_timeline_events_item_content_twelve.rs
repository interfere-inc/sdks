pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId(QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveCosineScore(QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveCosineScore),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_twelve_fix_release_id(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_twelve_cosine_score(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveCosineScore(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_twelve_fix_release_id(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_twelve_fix_release_id(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_twelve_cosine_score(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveCosineScore> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveCosineScore(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_twelve_cosine_score(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveCosineScore> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveCosineScore(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveFixReleaseId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelveCosineScore(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
