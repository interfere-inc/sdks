pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ExternalLinksTenantsRequest {
    #[serde(default)]
    pub args: ExternalLinksTenantsRequestArgs,
}

impl ExternalLinksTenantsRequest {
    pub fn builder() -> ExternalLinksTenantsRequestBuilder {
        <ExternalLinksTenantsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ExternalLinksTenantsRequestBuilder {
    args: Option<ExternalLinksTenantsRequestArgs>,
}

impl ExternalLinksTenantsRequestBuilder {
    pub fn args(mut self, value: ExternalLinksTenantsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ExternalLinksTenantsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](ExternalLinksTenantsRequestBuilder::args)
    pub fn build(self) -> Result<ExternalLinksTenantsRequest, BuildError> {
        Ok(ExternalLinksTenantsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

