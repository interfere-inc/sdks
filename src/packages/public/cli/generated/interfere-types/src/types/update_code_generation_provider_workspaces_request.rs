pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateCodeGenerationProviderWorkspacesRequest {
    #[serde(default)]
    pub args: UpdateCodeGenerationProviderWorkspacesRequestArgs,
}

impl UpdateCodeGenerationProviderWorkspacesRequest {
    pub fn builder() -> UpdateCodeGenerationProviderWorkspacesRequestBuilder {
        <UpdateCodeGenerationProviderWorkspacesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCodeGenerationProviderWorkspacesRequestBuilder {
    args: Option<UpdateCodeGenerationProviderWorkspacesRequestArgs>,
}

impl UpdateCodeGenerationProviderWorkspacesRequestBuilder {
    pub fn args(mut self, value: UpdateCodeGenerationProviderWorkspacesRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateCodeGenerationProviderWorkspacesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](UpdateCodeGenerationProviderWorkspacesRequestBuilder::args)
    pub fn build(self) -> Result<UpdateCodeGenerationProviderWorkspacesRequest, BuildError> {
        Ok(UpdateCodeGenerationProviderWorkspacesRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

