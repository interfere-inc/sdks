pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItem {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemZero(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemZero),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItem {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemZero(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_one(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_type(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_zero(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_zero(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_one(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_one(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_type(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_chart_doc_content_item_type(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDocContentItemType(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
