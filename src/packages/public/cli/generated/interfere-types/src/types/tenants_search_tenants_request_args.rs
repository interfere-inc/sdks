pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchTenantsRequestArgs {
    #[serde(default)]
    pub query: String,
}

impl SearchTenantsRequestArgs {
    pub fn builder() -> SearchTenantsRequestArgsBuilder {
        <SearchTenantsRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchTenantsRequestArgsBuilder {
    query: Option<String>,
}

impl SearchTenantsRequestArgsBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SearchTenantsRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`query`](SearchTenantsRequestArgsBuilder::query)
    pub fn build(self) -> Result<SearchTenantsRequestArgs, BuildError> {
        Ok(SearchTenantsRequestArgs {
            query: self.query.ok_or_else(|| BuildError::missing_field("query"))?,
        })
    }
}
