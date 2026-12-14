pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsNavigableResponseItemPriorityFloorBasis {
        QueryProblemsNavigableResponseItemPriorityFloorBasisApplied(QueryProblemsNavigableResponseItemPriorityFloorBasisApplied),

        QueryProblemsNavigableResponseItemPriorityFloorBasisRaised(QueryProblemsNavigableResponseItemPriorityFloorBasisRaised),
}

impl QueryProblemsNavigableResponseItemPriorityFloorBasis {
    pub fn is_query_problems_navigable_response_item_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsNavigableResponseItemPriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_navigable_response_item_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsNavigableResponseItemPriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_navigable_response_item_priority_floor_basis_applied(&self) -> Option<&QueryProblemsNavigableResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsNavigableResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_navigable_response_item_priority_floor_basis_applied(self) -> Option<QueryProblemsNavigableResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsNavigableResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_navigable_response_item_priority_floor_basis_raised(&self) -> Option<&QueryProblemsNavigableResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsNavigableResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_navigable_response_item_priority_floor_basis_raised(self) -> Option<QueryProblemsNavigableResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsNavigableResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsNavigableResponseItemPriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsNavigableResponseItemPriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsNavigableResponseItemPriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
