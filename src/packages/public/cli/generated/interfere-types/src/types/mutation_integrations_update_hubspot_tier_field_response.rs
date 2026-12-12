pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationIntegrationsUpdateHubspotTierFieldResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationIntegrationsUpdateHubspotTierFieldResponse {
    pub fn builder() -> MutationIntegrationsUpdateHubspotTierFieldResponseBuilder {
        <MutationIntegrationsUpdateHubspotTierFieldResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationIntegrationsUpdateHubspotTierFieldResponseBuilder {
    success: Option<bool>,
}

impl MutationIntegrationsUpdateHubspotTierFieldResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationIntegrationsUpdateHubspotTierFieldResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationIntegrationsUpdateHubspotTierFieldResponseBuilder::success)
    pub fn build(self) -> Result<MutationIntegrationsUpdateHubspotTierFieldResponse, BuildError> {
        Ok(MutationIntegrationsUpdateHubspotTierFieldResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
