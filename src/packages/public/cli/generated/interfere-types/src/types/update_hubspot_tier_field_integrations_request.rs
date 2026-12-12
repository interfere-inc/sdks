pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateHubspotTierFieldIntegrationsRequest {
    #[serde(default)]
    pub args: UpdateHubspotTierFieldIntegrationsRequestArgs,
}

impl UpdateHubspotTierFieldIntegrationsRequest {
    pub fn builder() -> UpdateHubspotTierFieldIntegrationsRequestBuilder {
        <UpdateHubspotTierFieldIntegrationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateHubspotTierFieldIntegrationsRequestBuilder {
    args: Option<UpdateHubspotTierFieldIntegrationsRequestArgs>,
}

impl UpdateHubspotTierFieldIntegrationsRequestBuilder {
    pub fn args(mut self, value: UpdateHubspotTierFieldIntegrationsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateHubspotTierFieldIntegrationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](UpdateHubspotTierFieldIntegrationsRequestBuilder::args)
    pub fn build(self) -> Result<UpdateHubspotTierFieldIntegrationsRequest, BuildError> {
        Ok(UpdateHubspotTierFieldIntegrationsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

