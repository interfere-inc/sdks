pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationWorkspacesUpdateInterceptResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationWorkspacesUpdateInterceptResponse {
    pub fn builder() -> MutationWorkspacesUpdateInterceptResponseBuilder {
        <MutationWorkspacesUpdateInterceptResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationWorkspacesUpdateInterceptResponseBuilder {
    success: Option<bool>,
}

impl MutationWorkspacesUpdateInterceptResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationWorkspacesUpdateInterceptResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationWorkspacesUpdateInterceptResponseBuilder::success)
    pub fn build(self) -> Result<MutationWorkspacesUpdateInterceptResponse, BuildError> {
        Ok(MutationWorkspacesUpdateInterceptResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
