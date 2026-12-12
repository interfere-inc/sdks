pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetAutoTopupWorkspacesRequest {
    #[serde(default)]
    pub args: SetAutoTopupWorkspacesRequestArgs,
}

impl SetAutoTopupWorkspacesRequest {
    pub fn builder() -> SetAutoTopupWorkspacesRequestBuilder {
        <SetAutoTopupWorkspacesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetAutoTopupWorkspacesRequestBuilder {
    args: Option<SetAutoTopupWorkspacesRequestArgs>,
}

impl SetAutoTopupWorkspacesRequestBuilder {
    pub fn args(mut self, value: SetAutoTopupWorkspacesRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetAutoTopupWorkspacesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](SetAutoTopupWorkspacesRequestBuilder::args)
    pub fn build(self) -> Result<SetAutoTopupWorkspacesRequest, BuildError> {
        Ok(SetAutoTopupWorkspacesRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

