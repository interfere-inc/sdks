pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryTenantsCountryUsersResponseItemSourceThree {
    #[serde(default)]
    pub name: String,
    pub r#type: QueryTenantsCountryUsersResponseItemSourceThreeType,
}

impl QueryTenantsCountryUsersResponseItemSourceThree {
    pub fn builder() -> QueryTenantsCountryUsersResponseItemSourceThreeBuilder {
        <QueryTenantsCountryUsersResponseItemSourceThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryTenantsCountryUsersResponseItemSourceThreeBuilder {
    name: Option<String>,
    r#type: Option<QueryTenantsCountryUsersResponseItemSourceThreeType>,
}

impl QueryTenantsCountryUsersResponseItemSourceThreeBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: QueryTenantsCountryUsersResponseItemSourceThreeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryTenantsCountryUsersResponseItemSourceThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryTenantsCountryUsersResponseItemSourceThreeBuilder::name)
    /// - [`r#type`](QueryTenantsCountryUsersResponseItemSourceThreeBuilder::r#type)
    pub fn build(self) -> Result<QueryTenantsCountryUsersResponseItemSourceThree, BuildError> {
        Ok(QueryTenantsCountryUsersResponseItemSourceThree {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
