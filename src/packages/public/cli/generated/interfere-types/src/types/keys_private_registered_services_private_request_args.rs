pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RegisteredServicesPrivateRequestArgs {
    #[serde(rename = "apiKeyId")]
    #[serde(default)]
    pub api_key_id: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub since: f64,
}

impl RegisteredServicesPrivateRequestArgs {
    pub fn builder() -> RegisteredServicesPrivateRequestArgsBuilder {
        <RegisteredServicesPrivateRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RegisteredServicesPrivateRequestArgsBuilder {
    api_key_id: Option<String>,
    since: Option<f64>,
}

impl RegisteredServicesPrivateRequestArgsBuilder {
    pub fn api_key_id(mut self, value: impl Into<String>) -> Self {
        self.api_key_id = Some(value.into());
        self
    }

    pub fn since(mut self, value: f64) -> Self {
        self.since = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RegisteredServicesPrivateRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`api_key_id`](RegisteredServicesPrivateRequestArgsBuilder::api_key_id)
    /// - [`since`](RegisteredServicesPrivateRequestArgsBuilder::since)
    pub fn build(self) -> Result<RegisteredServicesPrivateRequestArgs, BuildError> {
        Ok(RegisteredServicesPrivateRequestArgs {
            api_key_id: self.api_key_id.ok_or_else(|| BuildError::missing_field("api_key_id"))?,
            since: self.since.ok_or_else(|| BuildError::missing_field("since"))?,
        })
    }
}
