pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationWorkspacesUpdateCodeGenerationProviderResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationWorkspacesUpdateCodeGenerationProviderResponse {
    pub fn builder() -> MutationWorkspacesUpdateCodeGenerationProviderResponseBuilder {
        <MutationWorkspacesUpdateCodeGenerationProviderResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationWorkspacesUpdateCodeGenerationProviderResponseBuilder {
    success: Option<bool>,
}

impl MutationWorkspacesUpdateCodeGenerationProviderResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationWorkspacesUpdateCodeGenerationProviderResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationWorkspacesUpdateCodeGenerationProviderResponseBuilder::success)
    pub fn build(self) -> Result<MutationWorkspacesUpdateCodeGenerationProviderResponse, BuildError> {
        Ok(MutationWorkspacesUpdateCodeGenerationProviderResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
