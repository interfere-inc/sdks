pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolution {
        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero),

        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt),

        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionTwo(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionTwo),

        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolution {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_two(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionTwo(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_at(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_zero(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_zero(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_two(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionTwo> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_two(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionTwo> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_at(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_at(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolution {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionTwo(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionAt(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
