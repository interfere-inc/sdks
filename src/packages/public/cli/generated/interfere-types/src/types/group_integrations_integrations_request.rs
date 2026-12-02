pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct GroupIntegrationsIntegrationsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl GroupIntegrationsIntegrationsRequest {
    pub fn builder() -> GroupIntegrationsIntegrationsRequestBuilder {
        <GroupIntegrationsIntegrationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct GroupIntegrationsIntegrationsRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl GroupIntegrationsIntegrationsRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`GroupIntegrationsIntegrationsRequest`].
    pub fn build(self) -> Result<GroupIntegrationsIntegrationsRequest, BuildError> {
        Ok(GroupIntegrationsIntegrationsRequest {
            args: self.args,
        })
    }
}

