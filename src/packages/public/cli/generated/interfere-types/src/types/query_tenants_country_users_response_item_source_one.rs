pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryTenantsCountryUsersResponseItemSourceOne {
    pub name: QueryTenantsCountryUsersResponseItemSourceOneName,
    pub r#type: QueryTenantsCountryUsersResponseItemSourceOneType,
}

impl QueryTenantsCountryUsersResponseItemSourceOne {
    pub fn builder() -> QueryTenantsCountryUsersResponseItemSourceOneBuilder {
        <QueryTenantsCountryUsersResponseItemSourceOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryTenantsCountryUsersResponseItemSourceOneBuilder {
    name: Option<QueryTenantsCountryUsersResponseItemSourceOneName>,
    r#type: Option<QueryTenantsCountryUsersResponseItemSourceOneType>,
}

impl QueryTenantsCountryUsersResponseItemSourceOneBuilder {
    pub fn name(mut self, value: QueryTenantsCountryUsersResponseItemSourceOneName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryTenantsCountryUsersResponseItemSourceOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryTenantsCountryUsersResponseItemSourceOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryTenantsCountryUsersResponseItemSourceOneBuilder::name)
    /// - [`r#type`](QueryTenantsCountryUsersResponseItemSourceOneBuilder::r#type)
    pub fn build(self) -> Result<QueryTenantsCountryUsersResponseItemSourceOne, BuildError> {
        Ok(QueryTenantsCountryUsersResponseItemSourceOne {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
