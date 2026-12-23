pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchConsumersRequestArgs {
    #[serde(default)]
    pub query: String,
}

impl SearchConsumersRequestArgs {
    pub fn builder() -> SearchConsumersRequestArgsBuilder {
        <SearchConsumersRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchConsumersRequestArgsBuilder {
    query: Option<String>,
}

impl SearchConsumersRequestArgsBuilder {
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SearchConsumersRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`query`](SearchConsumersRequestArgsBuilder::query)
    pub fn build(self) -> Result<SearchConsumersRequestArgs, BuildError> {
        Ok(SearchConsumersRequestArgs {
            query: self.query.ok_or_else(|| BuildError::missing_field("query"))?,
        })
    }
}
