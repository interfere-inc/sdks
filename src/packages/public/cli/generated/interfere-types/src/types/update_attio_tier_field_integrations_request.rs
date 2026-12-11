pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAttioTierFieldIntegrationsRequest {
    #[serde(default)]
    pub args: UpdateAttioTierFieldIntegrationsRequestArgs,
}

impl UpdateAttioTierFieldIntegrationsRequest {
    pub fn builder() -> UpdateAttioTierFieldIntegrationsRequestBuilder {
        <UpdateAttioTierFieldIntegrationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAttioTierFieldIntegrationsRequestBuilder {
    args: Option<UpdateAttioTierFieldIntegrationsRequestArgs>,
}

impl UpdateAttioTierFieldIntegrationsRequestBuilder {
    pub fn args(mut self, value: UpdateAttioTierFieldIntegrationsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAttioTierFieldIntegrationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](UpdateAttioTierFieldIntegrationsRequestBuilder::args)
    pub fn build(self) -> Result<UpdateAttioTierFieldIntegrationsRequest, BuildError> {
        Ok(UpdateAttioTierFieldIntegrationsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

