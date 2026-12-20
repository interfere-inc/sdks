pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConnectionProviderMetadataFifteen {
    pub provider: ConnectionProviderMetadataFifteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl ConnectionProviderMetadataFifteen {
    pub fn builder() -> ConnectionProviderMetadataFifteenBuilder {
        <ConnectionProviderMetadataFifteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataFifteenBuilder {
    provider: Option<ConnectionProviderMetadataFifteenProvider>,
    installation_url: Option<String>,
}

impl ConnectionProviderMetadataFifteenBuilder {
    pub fn provider(mut self, value: ConnectionProviderMetadataFifteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataFifteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](ConnectionProviderMetadataFifteenBuilder::provider)
    pub fn build(self) -> Result<ConnectionProviderMetadataFifteen, BuildError> {
        Ok(ConnectionProviderMetadataFifteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
