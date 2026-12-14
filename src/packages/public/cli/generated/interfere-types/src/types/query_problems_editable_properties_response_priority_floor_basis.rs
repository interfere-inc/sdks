pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsEditablePropertiesResponsePriorityFloorBasis {
        QueryProblemsEditablePropertiesResponsePriorityFloorBasisApplied(QueryProblemsEditablePropertiesResponsePriorityFloorBasisApplied),

        QueryProblemsEditablePropertiesResponsePriorityFloorBasisRaised(QueryProblemsEditablePropertiesResponsePriorityFloorBasisRaised),
}

impl QueryProblemsEditablePropertiesResponsePriorityFloorBasis {
    pub fn is_query_problems_editable_properties_response_priority_floor_basis_applied(&self) -> bool {
        matches!(self, Self::QueryProblemsEditablePropertiesResponsePriorityFloorBasisApplied(_))
    }

    pub fn is_query_problems_editable_properties_response_priority_floor_basis_raised(&self) -> bool {
        matches!(self, Self::QueryProblemsEditablePropertiesResponsePriorityFloorBasisRaised(_))
    }


    pub fn as_query_problems_editable_properties_response_priority_floor_basis_applied(&self) -> Option<&QueryProblemsEditablePropertiesResponsePriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsEditablePropertiesResponsePriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_editable_properties_response_priority_floor_basis_applied(self) -> Option<QueryProblemsEditablePropertiesResponsePriorityFloorBasisApplied> {
        match self {
                    Self::QueryProblemsEditablePropertiesResponsePriorityFloorBasisApplied(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_editable_properties_response_priority_floor_basis_raised(&self) -> Option<&QueryProblemsEditablePropertiesResponsePriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsEditablePropertiesResponsePriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_editable_properties_response_priority_floor_basis_raised(self) -> Option<QueryProblemsEditablePropertiesResponsePriorityFloorBasisRaised> {
        match self {
                    Self::QueryProblemsEditablePropertiesResponsePriorityFloorBasisRaised(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsEditablePropertiesResponsePriorityFloorBasis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsEditablePropertiesResponsePriorityFloorBasisApplied(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsEditablePropertiesResponsePriorityFloorBasisRaised(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
