pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationWorkspacesDisableAutoTopupResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationWorkspacesDisableAutoTopupResponse {
    pub fn builder() -> MutationWorkspacesDisableAutoTopupResponseBuilder {
        <MutationWorkspacesDisableAutoTopupResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationWorkspacesDisableAutoTopupResponseBuilder {
    success: Option<bool>,
}

impl MutationWorkspacesDisableAutoTopupResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationWorkspacesDisableAutoTopupResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationWorkspacesDisableAutoTopupResponseBuilder::success)
    pub fn build(self) -> Result<MutationWorkspacesDisableAutoTopupResponse, BuildError> {
        Ok(MutationWorkspacesDisableAutoTopupResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
