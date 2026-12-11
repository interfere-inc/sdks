pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAttioTierFieldIntegrationsRequestArgs {
    #[serde(rename = "connectionId")]
    #[serde(default)]
    pub connection_id: String,
    #[serde(rename = "tierField")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier_field: Option<UpdateAttioTierFieldIntegrationsRequestArgsTierField>,
}

impl UpdateAttioTierFieldIntegrationsRequestArgs {
    pub fn builder() -> UpdateAttioTierFieldIntegrationsRequestArgsBuilder {
        <UpdateAttioTierFieldIntegrationsRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAttioTierFieldIntegrationsRequestArgsBuilder {
    connection_id: Option<String>,
    tier_field: Option<UpdateAttioTierFieldIntegrationsRequestArgsTierField>,
}

impl UpdateAttioTierFieldIntegrationsRequestArgsBuilder {
    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    pub fn tier_field(mut self, value: UpdateAttioTierFieldIntegrationsRequestArgsTierField) -> Self {
        self.tier_field = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAttioTierFieldIntegrationsRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`connection_id`](UpdateAttioTierFieldIntegrationsRequestArgsBuilder::connection_id)
    pub fn build(self) -> Result<UpdateAttioTierFieldIntegrationsRequestArgs, BuildError> {
        Ok(UpdateAttioTierFieldIntegrationsRequestArgs {
            connection_id: self.connection_id.ok_or_else(|| BuildError::missing_field("connection_id"))?,
            tier_field: self.tier_field,
        })
    }
}
