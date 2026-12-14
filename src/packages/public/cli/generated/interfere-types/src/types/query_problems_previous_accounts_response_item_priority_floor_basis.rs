pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsPreviousAccountsResponseItemPriorityFloorBasis {
        QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisApplied(QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisApplied),

        QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisRaised(QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisRaised),
}

impl QueryProblemsPreviousAccountsResponseItemPriorityFloorBasis {
    pub fn is_query_problems_previous_accounts_response_item_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_previous_accounts_response_item_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_previous_accounts_response_item_priority_floor_basis_applied(&self) -> Option<&QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_previous_accounts_response_item_priority_floor_basis_applied(self) -> Option<QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_previous_accounts_response_item_priority_floor_basis_raised(&self) -> Option<&QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_previous_accounts_response_item_priority_floor_basis_raised(self) -> Option<QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsPreviousAccountsResponseItemPriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsPreviousAccountsResponseItemPriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
