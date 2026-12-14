pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsMergePartnersResponseItemPriorityFloorBasis {
        QueryProblemsMergePartnersResponseItemPriorityFloorBasisApplied(QueryProblemsMergePartnersResponseItemPriorityFloorBasisApplied),

        QueryProblemsMergePartnersResponseItemPriorityFloorBasisRaised(QueryProblemsMergePartnersResponseItemPriorityFloorBasisRaised),
}

impl QueryProblemsMergePartnersResponseItemPriorityFloorBasis {
    pub fn is_query_problems_merge_partners_response_item_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsMergePartnersResponseItemPriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_merge_partners_response_item_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsMergePartnersResponseItemPriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_merge_partners_response_item_priority_floor_basis_applied(&self) -> Option<&QueryProblemsMergePartnersResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsMergePartnersResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_merge_partners_response_item_priority_floor_basis_applied(self) -> Option<QueryProblemsMergePartnersResponseItemPriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsMergePartnersResponseItemPriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_merge_partners_response_item_priority_floor_basis_raised(&self) -> Option<&QueryProblemsMergePartnersResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsMergePartnersResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_merge_partners_response_item_priority_floor_basis_raised(self) -> Option<QueryProblemsMergePartnersResponseItemPriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsMergePartnersResponseItemPriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsMergePartnersResponseItemPriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsMergePartnersResponseItemPriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsMergePartnersResponseItemPriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
