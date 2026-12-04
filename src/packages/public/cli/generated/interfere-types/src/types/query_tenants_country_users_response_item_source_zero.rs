pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryTenantsCountryUsersResponseItemSourceZero {
    pub name: QueryTenantsCountryUsersResponseItemSourceZeroName,
    pub r#type: QueryTenantsCountryUsersResponseItemSourceZeroType,
}

impl QueryTenantsCountryUsersResponseItemSourceZero {
    pub fn builder() -> QueryTenantsCountryUsersResponseItemSourceZeroBuilder {
        <QueryTenantsCountryUsersResponseItemSourceZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryTenantsCountryUsersResponseItemSourceZeroBuilder {
    name: Option<QueryTenantsCountryUsersResponseItemSourceZeroName>,
    r#type: Option<QueryTenantsCountryUsersResponseItemSourceZeroType>,
}

impl QueryTenantsCountryUsersResponseItemSourceZeroBuilder {
    pub fn name(mut self, value: QueryTenantsCountryUsersResponseItemSourceZeroName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryTenantsCountryUsersResponseItemSourceZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryTenantsCountryUsersResponseItemSourceZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryTenantsCountryUsersResponseItemSourceZeroBuilder::name)
    /// - [`r#type`](QueryTenantsCountryUsersResponseItemSourceZeroBuilder::r#type)
    pub fn build(self) -> Result<QueryTenantsCountryUsersResponseItemSourceZero, BuildError> {
        Ok(QueryTenantsCountryUsersResponseItemSourceZero {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
