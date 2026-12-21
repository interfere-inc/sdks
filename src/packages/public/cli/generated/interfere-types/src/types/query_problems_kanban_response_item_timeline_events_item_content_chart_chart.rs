pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChart {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxis(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxis),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChart {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_chart_chart_axis(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxis(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_chart_chart_slices(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_chart_chart_axis(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxis> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxis(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_chart_chart_axis(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxis> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxis(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_chart_chart_slices(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_chart_chart_slices(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartAxis(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChartSlices(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
