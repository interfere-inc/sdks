pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteen {
    pub provider: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteen {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteenBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteenBuilder {
    provider: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteenProvider>,
    installation_url: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteenBuilder {
    pub fn provider(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteenBuilder::provider)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteen, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataFifteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
