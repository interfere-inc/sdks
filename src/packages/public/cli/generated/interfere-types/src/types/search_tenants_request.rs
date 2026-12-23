pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchTenantsRequest {
    #[serde(default)]
    pub args: SearchTenantsRequestArgs,
}

impl SearchTenantsRequest {
    pub fn builder() -> SearchTenantsRequestBuilder {
        <SearchTenantsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchTenantsRequestBuilder {
    args: Option<SearchTenantsRequestArgs>,
}

impl SearchTenantsRequestBuilder {
    pub fn args(mut self, value: SearchTenantsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchTenantsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](SearchTenantsRequestBuilder::args)
    pub fn build(self) -> Result<SearchTenantsRequest, BuildError> {
        Ok(SearchTenantsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

