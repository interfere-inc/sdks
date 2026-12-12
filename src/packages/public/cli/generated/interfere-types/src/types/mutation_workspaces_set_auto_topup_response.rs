pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationWorkspacesSetAutoTopupResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationWorkspacesSetAutoTopupResponse {
    pub fn builder() -> MutationWorkspacesSetAutoTopupResponseBuilder {
        <MutationWorkspacesSetAutoTopupResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationWorkspacesSetAutoTopupResponseBuilder {
    success: Option<bool>,
}

impl MutationWorkspacesSetAutoTopupResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationWorkspacesSetAutoTopupResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationWorkspacesSetAutoTopupResponseBuilder::success)
    pub fn build(self) -> Result<MutationWorkspacesSetAutoTopupResponse, BuildError> {
        Ok(MutationWorkspacesSetAutoTopupResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
