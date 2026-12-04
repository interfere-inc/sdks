pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryTenantsCountryUsersResponseItemSourceTwo {
    pub name: QueryTenantsCountryUsersResponseItemSourceTwoName,
    pub r#type: QueryTenantsCountryUsersResponseItemSourceTwoType,
}

impl QueryTenantsCountryUsersResponseItemSourceTwo {
    pub fn builder() -> QueryTenantsCountryUsersResponseItemSourceTwoBuilder {
        <QueryTenantsCountryUsersResponseItemSourceTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryTenantsCountryUsersResponseItemSourceTwoBuilder {
    name: Option<QueryTenantsCountryUsersResponseItemSourceTwoName>,
    r#type: Option<QueryTenantsCountryUsersResponseItemSourceTwoType>,
}

impl QueryTenantsCountryUsersResponseItemSourceTwoBuilder {
    pub fn name(mut self, value: QueryTenantsCountryUsersResponseItemSourceTwoName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryTenantsCountryUsersResponseItemSourceTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryTenantsCountryUsersResponseItemSourceTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryTenantsCountryUsersResponseItemSourceTwoBuilder::name)
    /// - [`r#type`](QueryTenantsCountryUsersResponseItemSourceTwoBuilder::r#type)
    pub fn build(self) -> Result<QueryTenantsCountryUsersResponseItemSourceTwo, BuildError> {
        Ok(QueryTenantsCountryUsersResponseItemSourceTwo {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
