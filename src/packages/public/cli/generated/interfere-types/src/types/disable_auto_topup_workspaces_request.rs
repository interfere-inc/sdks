pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct DisableAutoTopupWorkspacesRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
}

impl DisableAutoTopupWorkspacesRequest {
    pub fn builder() -> DisableAutoTopupWorkspacesRequestBuilder {
        <DisableAutoTopupWorkspacesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct DisableAutoTopupWorkspacesRequestBuilder {
    args: Option<serde_json::Value>,
}

impl DisableAutoTopupWorkspacesRequestBuilder {
    pub fn args(mut self, value: serde_json::Value) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`DisableAutoTopupWorkspacesRequest`].
    pub fn build(self) -> Result<DisableAutoTopupWorkspacesRequest, BuildError> {
        Ok(DisableAutoTopupWorkspacesRequest {
            args: self.args,
        })
    }
}

