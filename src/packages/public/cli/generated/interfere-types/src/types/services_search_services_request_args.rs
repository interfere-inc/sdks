pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchServicesRequestArgs {
    #[serde(default)]
    pub query: String,
}

impl SearchServicesRequestArgs {
    pub fn builder() -> SearchServicesRequestArgsBuilder {
        <SearchServicesRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchServicesRequestArgsBuilder {
    query: Option<String>,
}

impl SearchServicesRequestArgsBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SearchServicesRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`query`](SearchServicesRequestArgsBuilder::query)
    pub fn build(self) -> Result<SearchServicesRequestArgs, BuildError> {
        Ok(SearchServicesRequestArgs {
            query: self.query.ok_or_else(|| BuildError::missing_field("query"))?,
        })
    }
}
