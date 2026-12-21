pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationWorkspacesRequireSignedIdentitiesResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationWorkspacesRequireSignedIdentitiesResponse {
    pub fn builder() -> MutationWorkspacesRequireSignedIdentitiesResponseBuilder {
        <MutationWorkspacesRequireSignedIdentitiesResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationWorkspacesRequireSignedIdentitiesResponseBuilder {
    success: Option<bool>,
}

impl MutationWorkspacesRequireSignedIdentitiesResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationWorkspacesRequireSignedIdentitiesResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationWorkspacesRequireSignedIdentitiesResponseBuilder::success)
    pub fn build(self) -> Result<MutationWorkspacesRequireSignedIdentitiesResponse, BuildError> {
        Ok(MutationWorkspacesRequireSignedIdentitiesResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
