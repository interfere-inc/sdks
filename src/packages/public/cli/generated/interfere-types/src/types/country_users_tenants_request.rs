pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CountryUsersTenantsRequest {
    #[serde(default)]
    pub args: CountryUsersTenantsRequestArgs,
}

impl CountryUsersTenantsRequest {
    pub fn builder() -> CountryUsersTenantsRequestBuilder {
        <CountryUsersTenantsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CountryUsersTenantsRequestBuilder {
    args: Option<CountryUsersTenantsRequestArgs>,
}

impl CountryUsersTenantsRequestBuilder {
    pub fn args(mut self, value: CountryUsersTenantsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CountryUsersTenantsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](CountryUsersTenantsRequestBuilder::args)
    pub fn build(self) -> Result<CountryUsersTenantsRequest, BuildError> {
        Ok(CountryUsersTenantsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

