pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceipt {
        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero),

        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection),

        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceipt {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_zero(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_connection(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_kind(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_zero(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_zero(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_connection(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_connection(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_kind(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_resolution_receipt_receipt_kind(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceipt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
