pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsListResponseItemPriorityFloorBasis {
        QueryProblemsListResponseItemPriorityFloorBasisApplied(QueryProblemsListResponseItemPriorityFloorBasisApplied),

        QueryProblemsListResponseItemPriorityFloorBasisRaised(QueryProblemsListResponseItemPriorityFloorBasisRaised),
}

impl QueryProblemsListResponseItemPriorityFloorBasis {
    pub fn is_query_problems_list_response_item_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsListResponseItemPriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_list_response_item_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsListResponseItemPriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_list_response_item_priority_floor_basis_applied(&self) -> Option<&QueryProblemsListResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsListResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_list_response_item_priority_floor_basis_applied(self) -> Option<QueryProblemsListResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsListResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_list_response_item_priority_floor_basis_raised(&self) -> Option<&QueryProblemsListResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsListResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_list_response_item_priority_floor_basis_raised(self) -> Option<QueryProblemsListResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsListResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsListResponseItemPriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsListResponseItemPriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsListResponseItemPriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
