pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RequireSignedIdentitiesWorkspacesRequest {
    #[serde(default)]
    pub args: HashMap<String, serde_json::Value>,
}

impl RequireSignedIdentitiesWorkspacesRequest {
    pub fn builder() -> RequireSignedIdentitiesWorkspacesRequestBuilder {
        <RequireSignedIdentitiesWorkspacesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RequireSignedIdentitiesWorkspacesRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl RequireSignedIdentitiesWorkspacesRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RequireSignedIdentitiesWorkspacesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](RequireSignedIdentitiesWorkspacesRequestBuilder::args)
    pub fn build(self) -> Result<RequireSignedIdentitiesWorkspacesRequest, BuildError> {
        Ok(RequireSignedIdentitiesWorkspacesRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

