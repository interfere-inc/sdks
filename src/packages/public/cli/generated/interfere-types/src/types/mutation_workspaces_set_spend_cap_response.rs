pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationWorkspacesSetSpendCapResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationWorkspacesSetSpendCapResponse {
    pub fn builder() -> MutationWorkspacesSetSpendCapResponseBuilder {
        <MutationWorkspacesSetSpendCapResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationWorkspacesSetSpendCapResponseBuilder {
    success: Option<bool>,
}

impl MutationWorkspacesSetSpendCapResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationWorkspacesSetSpendCapResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationWorkspacesSetSpendCapResponseBuilder::success)
    pub fn build(self) -> Result<MutationWorkspacesSetSpendCapResponse, BuildError> {
        Ok(MutationWorkspacesSetSpendCapResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
