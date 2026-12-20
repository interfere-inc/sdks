pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteen {
    pub provider: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteen {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenBuilder {
    provider: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenProvider>,
    installation_url: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenBuilder {
    pub fn provider(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteenBuilder::provider)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteen, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFourteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
