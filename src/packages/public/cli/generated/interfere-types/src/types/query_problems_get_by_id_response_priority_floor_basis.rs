pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsGetByIdResponsePriorityFloorBasis {
        QueryProblemsGetByIdResponsePriorityFloorBasisApplied(QueryProblemsGetByIdResponsePriorityFloorBasisApplied),

        QueryProblemsGetByIdResponsePriorityFloorBasisRaised(QueryProblemsGetByIdResponsePriorityFloorBasisRaised),
}

impl QueryProblemsGetByIdResponsePriorityFloorBasis {
    pub fn is_query_problems_get_by_id_response_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponsePriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_get_by_id_response_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponsePriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_get_by_id_response_priority_floor_basis_applied(&self) -> Option<&QueryProblemsGetByIdResponsePriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsGetByIdResponsePriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_priority_floor_basis_applied(self) -> Option<QueryProblemsGetByIdResponsePriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsGetByIdResponsePriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_priority_floor_basis_raised(&self) -> Option<&QueryProblemsGetByIdResponsePriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsGetByIdResponsePriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_priority_floor_basis_raised(self) -> Option<QueryProblemsGetByIdResponsePriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsGetByIdResponsePriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsGetByIdResponsePriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsGetByIdResponsePriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponsePriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
