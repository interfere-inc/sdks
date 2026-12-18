pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsEditableResponseItemPriorityFloorBasis {
        QueryProblemsEditableResponseItemPriorityFloorBasisApplied(QueryProblemsEditableResponseItemPriorityFloorBasisApplied),

        QueryProblemsEditableResponseItemPriorityFloorBasisRaised(QueryProblemsEditableResponseItemPriorityFloorBasisRaised),
}

impl QueryProblemsEditableResponseItemPriorityFloorBasis {
    pub fn is_query_problems_editable_response_item_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsEditableResponseItemPriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_editable_response_item_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsEditableResponseItemPriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_editable_response_item_priority_floor_basis_applied(&self) -> Option<&QueryProblemsEditableResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsEditableResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_editable_response_item_priority_floor_basis_applied(self) -> Option<QueryProblemsEditableResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsEditableResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_editable_response_item_priority_floor_basis_raised(&self) -> Option<&QueryProblemsEditableResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsEditableResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_editable_response_item_priority_floor_basis_raised(self) -> Option<QueryProblemsEditableResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsEditableResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsEditableResponseItemPriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsEditableResponseItemPriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsEditableResponseItemPriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
