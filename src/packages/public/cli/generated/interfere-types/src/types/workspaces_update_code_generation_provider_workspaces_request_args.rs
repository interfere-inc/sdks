pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateCodeGenerationProviderWorkspacesRequestArgs {
    #[serde(rename = "codeGenerationConnectionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_generation_connection_id: Option<String>,
}

impl UpdateCodeGenerationProviderWorkspacesRequestArgs {
    pub fn builder() -> UpdateCodeGenerationProviderWorkspacesRequestArgsBuilder {
        <UpdateCodeGenerationProviderWorkspacesRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateCodeGenerationProviderWorkspacesRequestArgsBuilder {
    code_generation_connection_id: Option<String>,
}

impl UpdateCodeGenerationProviderWorkspacesRequestArgsBuilder {
    pub fn code_generation_connection_id(mut self, value: impl Into<String>) -> Self {
        self.code_generation_connection_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UpdateCodeGenerationProviderWorkspacesRequestArgs`].
    pub fn build(self) -> Result<UpdateCodeGenerationProviderWorkspacesRequestArgs, BuildError> {
        Ok(UpdateCodeGenerationProviderWorkspacesRequestArgs {
            code_generation_connection_id: self.code_generation_connection_id,
        })
    }
}
