pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SearchServicesRequest {
    #[serde(default)]
    pub args: SearchServicesRequestArgs,
}

impl SearchServicesRequest {
    pub fn builder() -> SearchServicesRequestBuilder {
        <SearchServicesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SearchServicesRequestBuilder {
    args: Option<SearchServicesRequestArgs>,
}

impl SearchServicesRequestBuilder {
    pub fn args(mut self, value: SearchServicesRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SearchServicesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](SearchServicesRequestBuilder::args)
    pub fn build(self) -> Result<SearchServicesRequest, BuildError> {
        Ok(SearchServicesRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

