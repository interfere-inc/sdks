pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AttioInstallationIntegrationsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl AttioInstallationIntegrationsRequest {
    pub fn builder() -> AttioInstallationIntegrationsRequestBuilder {
        <AttioInstallationIntegrationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AttioInstallationIntegrationsRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl AttioInstallationIntegrationsRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AttioInstallationIntegrationsRequest`].
    pub fn build(self) -> Result<AttioInstallationIntegrationsRequest, BuildError> {
        Ok(AttioInstallationIntegrationsRequest {
            args: self.args,
        })
    }
}

