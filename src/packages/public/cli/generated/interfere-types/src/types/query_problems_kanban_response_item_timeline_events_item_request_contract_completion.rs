pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletion {
        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind),

        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern),

        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName),

        QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletion {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_action_kind(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_concern(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_integration_name(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_gap_kind(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_action_kind(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_action_kind(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_concern(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_concern(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_integration_name(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_integration_name(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_gap_kind(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_request_contract_completion_gap_kind(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionActionKind(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionConcern(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionGapKind(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
