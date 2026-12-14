pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemPriorityFloorBasis {
        QueryProblemsKanbanResponseItemPriorityFloorBasisApplied(QueryProblemsKanbanResponseItemPriorityFloorBasisApplied),

        QueryProblemsKanbanResponseItemPriorityFloorBasisRaised(QueryProblemsKanbanResponseItemPriorityFloorBasisRaised),
}

impl QueryProblemsKanbanResponseItemPriorityFloorBasis {
    pub fn is_query_problems_kanban_response_item_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemPriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_kanban_response_item_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemPriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_kanban_response_item_priority_floor_basis_applied(&self) -> Option<&QueryProblemsKanbanResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsKanbanResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_priority_floor_basis_applied(self) -> Option<QueryProblemsKanbanResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsKanbanResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_priority_floor_basis_raised(&self) -> Option<&QueryProblemsKanbanResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsKanbanResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_priority_floor_basis_raised(self) -> Option<QueryProblemsKanbanResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsKanbanResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemPriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemPriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemPriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
