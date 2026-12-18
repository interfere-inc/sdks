pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsNavigationAnchorResponsePriorityFloorBasis {
        QueryProblemsNavigationAnchorResponsePriorityFloorBasisApplied(QueryProblemsNavigationAnchorResponsePriorityFloorBasisApplied),

        QueryProblemsNavigationAnchorResponsePriorityFloorBasisRaised(QueryProblemsNavigationAnchorResponsePriorityFloorBasisRaised),
}

impl QueryProblemsNavigationAnchorResponsePriorityFloorBasis {
    pub fn is_query_problems_navigation_anchor_response_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsNavigationAnchorResponsePriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_navigation_anchor_response_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsNavigationAnchorResponsePriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_navigation_anchor_response_priority_floor_basis_applied(&self) -> Option<&QueryProblemsNavigationAnchorResponsePriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsNavigationAnchorResponsePriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_navigation_anchor_response_priority_floor_basis_applied(self) -> Option<QueryProblemsNavigationAnchorResponsePriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsNavigationAnchorResponsePriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_navigation_anchor_response_priority_floor_basis_raised(&self) -> Option<&QueryProblemsNavigationAnchorResponsePriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsNavigationAnchorResponsePriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_navigation_anchor_response_priority_floor_basis_raised(self) -> Option<QueryProblemsNavigationAnchorResponsePriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsNavigationAnchorResponsePriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsNavigationAnchorResponsePriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsNavigationAnchorResponsePriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsNavigationAnchorResponsePriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
