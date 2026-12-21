pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissal {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero(QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId(QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissal {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_dismissal_dismissal_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_dismissal_dismissal_problem_id(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_dismissal_dismissal_zero(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_dismissal_dismissal_zero(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_dismissal_dismissal_problem_id(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_dismissal_dismissal_problem_id(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
