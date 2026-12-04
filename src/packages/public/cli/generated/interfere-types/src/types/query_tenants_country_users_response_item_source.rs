pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum QueryTenantsCountryUsersResponseItemSource {
        QueryTenantsCountryUsersResponseItemSourceZero(QueryTenantsCountryUsersResponseItemSourceZero),

        QueryTenantsCountryUsersResponseItemSourceOne(QueryTenantsCountryUsersResponseItemSourceOne),

        QueryTenantsCountryUsersResponseItemSourceTwo(QueryTenantsCountryUsersResponseItemSourceTwo),

        QueryTenantsCountryUsersResponseItemSourceThree(QueryTenantsCountryUsersResponseItemSourceThree),
}

impl QueryTenantsCountryUsersResponseItemSource {
    pub fn is_query_tenants_country_users_response_item_source_zero(&self) -> bool {
        matches!(self, Self::QueryTenantsCountryUsersResponseItemSourceZero(_))
    }

    pub fn is_query_tenants_country_users_response_item_source_one(&self) -> bool {
        matches!(self, Self::QueryTenantsCountryUsersResponseItemSourceOne(_))
    }

    pub fn is_query_tenants_country_users_response_item_source_two(&self) -> bool {
        matches!(self, Self::QueryTenantsCountryUsersResponseItemSourceTwo(_))
    }

    pub fn is_query_tenants_country_users_response_item_source_three(&self) -> bool {
        matches!(self, Self::QueryTenantsCountryUsersResponseItemSourceThree(_))
    }


    pub fn as_query_tenants_country_users_response_item_source_zero(&self) -> Option<&QueryTenantsCountryUsersResponseItemSourceZero> {
        match self {
                    Self::QueryTenantsCountryUsersResponseItemSourceZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_tenants_country_users_response_item_source_zero(self) -> Option<QueryTenantsCountryUsersResponseItemSourceZero> {
        match self {
                    Self::QueryTenantsCountryUsersResponseItemSourceZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_tenants_country_users_response_item_source_one(&self) -> Option<&QueryTenantsCountryUsersResponseItemSourceOne> {
        match self {
                    Self::QueryTenantsCountryUsersResponseItemSourceOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_tenants_country_users_response_item_source_one(self) -> Option<QueryTenantsCountryUsersResponseItemSourceOne> {
        match self {
                    Self::QueryTenantsCountryUsersResponseItemSourceOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_tenants_country_users_response_item_source_two(&self) -> Option<&QueryTenantsCountryUsersResponseItemSourceTwo> {
        match self {
                    Self::QueryTenantsCountryUsersResponseItemSourceTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_tenants_country_users_response_item_source_two(self) -> Option<QueryTenantsCountryUsersResponseItemSourceTwo> {
        match self {
                    Self::QueryTenantsCountryUsersResponseItemSourceTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_tenants_country_users_response_item_source_three(&self) -> Option<&QueryTenantsCountryUsersResponseItemSourceThree> {
        match self {
                    Self::QueryTenantsCountryUsersResponseItemSourceThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_tenants_country_users_response_item_source_three(self) -> Option<QueryTenantsCountryUsersResponseItemSourceThree> {
        match self {
                    Self::QueryTenantsCountryUsersResponseItemSourceThree(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryTenantsCountryUsersResponseItemSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryTenantsCountryUsersResponseItemSourceZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryTenantsCountryUsersResponseItemSourceOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryTenantsCountryUsersResponseItemSourceTwo(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryTenantsCountryUsersResponseItemSourceThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
