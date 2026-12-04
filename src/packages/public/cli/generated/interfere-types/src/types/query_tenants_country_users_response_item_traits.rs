pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryTenantsCountryUsersResponseItemTraits {
        String(String),

        Double(f64),

        Boolean(bool),

        OptionalQueryTenantsCountryUsersResponseItemTraitsThreeItemList(Vec<Option<QueryTenantsCountryUsersResponseItemTraitsThreeItem>>),

        StringToOptionalQueryTenantsCountryUsersResponseItemTraitsFourValueMap(HashMap<String, Option<QueryTenantsCountryUsersResponseItemTraitsFourValue>>),
}

impl QueryTenantsCountryUsersResponseItemTraits {
    pub fn is_string(&self) -> bool {
        matches!(self, Self::String(_))
    }

    pub fn is_double(&self) -> bool {
        matches!(self, Self::Double(_))
    }

    pub fn is_boolean(&self) -> bool {
        matches!(self, Self::Boolean(_))
    }

    pub fn is_optional_query_tenants_country_users_response_item_traits_three_item_list(&self) -> bool {
        matches!(self, Self::OptionalQueryTenantsCountryUsersResponseItemTraitsThreeItemList(_))
    }

    pub fn is_string_to_optional_query_tenants_country_users_response_item_traits_four_value_map(&self) -> bool {
        matches!(self, Self::StringToOptionalQueryTenantsCountryUsersResponseItemTraitsFourValueMap(_))
    }


    pub fn as_string(&self) -> Option<&str> {
        match self {
                    Self::String(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
                    Self::String(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_double(&self) -> Option<&f64> {
        match self {
                    Self::Double(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_double(self) -> Option<f64> {
        match self {
                    Self::Double(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_boolean(&self) -> Option<&bool> {
        match self {
                    Self::Boolean(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_boolean(self) -> Option<bool> {
        match self {
                    Self::Boolean(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_optional_query_tenants_country_users_response_item_traits_three_item_list(&self) -> Option<&Vec<Option<QueryTenantsCountryUsersResponseItemTraitsThreeItem>>> {
        match self {
                    Self::OptionalQueryTenantsCountryUsersResponseItemTraitsThreeItemList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_optional_query_tenants_country_users_response_item_traits_three_item_list(self) -> Option<Vec<Option<QueryTenantsCountryUsersResponseItemTraitsThreeItem>>> {
        match self {
                    Self::OptionalQueryTenantsCountryUsersResponseItemTraitsThreeItemList(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_string_to_optional_query_tenants_country_users_response_item_traits_four_value_map(&self) -> Option<&HashMap<String, Option<QueryTenantsCountryUsersResponseItemTraitsFourValue>>> {
        match self {
                    Self::StringToOptionalQueryTenantsCountryUsersResponseItemTraitsFourValueMap(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_string_to_optional_query_tenants_country_users_response_item_traits_four_value_map(self) -> Option<HashMap<String, Option<QueryTenantsCountryUsersResponseItemTraitsFourValue>>> {
        match self {
                    Self::StringToOptionalQueryTenantsCountryUsersResponseItemTraitsFourValueMap(value) => Some(value),
                    _ => None,
                }
    }
}
