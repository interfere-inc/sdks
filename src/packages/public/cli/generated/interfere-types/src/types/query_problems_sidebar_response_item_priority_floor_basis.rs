pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsSidebarResponseItemPriorityFloorBasis {
        QueryProblemsSidebarResponseItemPriorityFloorBasisApplied(QueryProblemsSidebarResponseItemPriorityFloorBasisApplied),

        QueryProblemsSidebarResponseItemPriorityFloorBasisRaised(QueryProblemsSidebarResponseItemPriorityFloorBasisRaised),
}

impl QueryProblemsSidebarResponseItemPriorityFloorBasis {
    pub fn is_query_problems_sidebar_response_item_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsSidebarResponseItemPriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_sidebar_response_item_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsSidebarResponseItemPriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_sidebar_response_item_priority_floor_basis_applied(&self) -> Option<&QueryProblemsSidebarResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsSidebarResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_sidebar_response_item_priority_floor_basis_applied(self) -> Option<QueryProblemsSidebarResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsSidebarResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_sidebar_response_item_priority_floor_basis_raised(&self) -> Option<&QueryProblemsSidebarResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsSidebarResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_sidebar_response_item_priority_floor_basis_raised(self) -> Option<QueryProblemsSidebarResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsSidebarResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsSidebarResponseItemPriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsSidebarResponseItemPriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsSidebarResponseItemPriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
