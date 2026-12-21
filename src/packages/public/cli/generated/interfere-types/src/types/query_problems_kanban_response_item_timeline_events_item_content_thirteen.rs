pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen_cause(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen_one(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
