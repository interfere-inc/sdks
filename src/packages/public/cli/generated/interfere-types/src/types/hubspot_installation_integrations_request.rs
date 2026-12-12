pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct HubspotInstallationIntegrationsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl HubspotInstallationIntegrationsRequest {
    pub fn builder() -> HubspotInstallationIntegrationsRequestBuilder {
        <HubspotInstallationIntegrationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HubspotInstallationIntegrationsRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl HubspotInstallationIntegrationsRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`HubspotInstallationIntegrationsRequest`].
    pub fn build(self) -> Result<HubspotInstallationIntegrationsRequest, BuildError> {
        Ok(HubspotInstallationIntegrationsRequest {
            args: self.args,
        })
    }
}

