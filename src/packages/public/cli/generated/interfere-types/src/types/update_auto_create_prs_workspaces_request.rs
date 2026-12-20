pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAutoCreatePrsWorkspacesRequest {
    #[serde(default)]
    pub args: UpdateAutoCreatePrsWorkspacesRequestArgs,
}

impl UpdateAutoCreatePrsWorkspacesRequest {
    pub fn builder() -> UpdateAutoCreatePrsWorkspacesRequestBuilder {
        <UpdateAutoCreatePrsWorkspacesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAutoCreatePrsWorkspacesRequestBuilder {
    args: Option<UpdateAutoCreatePrsWorkspacesRequestArgs>,
}

impl UpdateAutoCreatePrsWorkspacesRequestBuilder {
    pub fn args(mut self, value: UpdateAutoCreatePrsWorkspacesRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAutoCreatePrsWorkspacesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](UpdateAutoCreatePrsWorkspacesRequestBuilder::args)
    pub fn build(self) -> Result<UpdateAutoCreatePrsWorkspacesRequest, BuildError> {
        Ok(UpdateAutoCreatePrsWorkspacesRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

