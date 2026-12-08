pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationIntegrationsUpdateAttioTierFieldResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationIntegrationsUpdateAttioTierFieldResponse {
    pub fn builder() -> MutationIntegrationsUpdateAttioTierFieldResponseBuilder {
        <MutationIntegrationsUpdateAttioTierFieldResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationIntegrationsUpdateAttioTierFieldResponseBuilder {
    success: Option<bool>,
}

impl MutationIntegrationsUpdateAttioTierFieldResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationIntegrationsUpdateAttioTierFieldResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationIntegrationsUpdateAttioTierFieldResponseBuilder::success)
    pub fn build(self) -> Result<MutationIntegrationsUpdateAttioTierFieldResponse, BuildError> {
        Ok(MutationIntegrationsUpdateAttioTierFieldResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
