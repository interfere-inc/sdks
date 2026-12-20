pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConnectionProviderMetadataThirteen {
    pub provider: ConnectionProviderMetadataThirteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl ConnectionProviderMetadataThirteen {
    pub fn builder() -> ConnectionProviderMetadataThirteenBuilder {
        <ConnectionProviderMetadataThirteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataThirteenBuilder {
    provider: Option<ConnectionProviderMetadataThirteenProvider>,
    installation_url: Option<String>,
}

impl ConnectionProviderMetadataThirteenBuilder {
    pub fn provider(mut self, value: ConnectionProviderMetadataThirteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataThirteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](ConnectionProviderMetadataThirteenBuilder::provider)
    pub fn build(self) -> Result<ConnectionProviderMetadataThirteen, BuildError> {
        Ok(ConnectionProviderMetadataThirteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
