pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConnectionProviderMetadataFourteen {
    pub provider: ConnectionProviderMetadataFourteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl ConnectionProviderMetadataFourteen {
    pub fn builder() -> ConnectionProviderMetadataFourteenBuilder {
        <ConnectionProviderMetadataFourteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataFourteenBuilder {
    provider: Option<ConnectionProviderMetadataFourteenProvider>,
    installation_url: Option<String>,
}

impl ConnectionProviderMetadataFourteenBuilder {
    pub fn provider(mut self, value: ConnectionProviderMetadataFourteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataFourteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](ConnectionProviderMetadataFourteenBuilder::provider)
    pub fn build(self) -> Result<ConnectionProviderMetadataFourteen, BuildError> {
        Ok(ConnectionProviderMetadataFourteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
