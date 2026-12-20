pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteen {
    pub provider: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteen {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenBuilder {
    provider: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenProvider>,
    installation_url: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenBuilder {
    pub fn provider(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteenBuilder::provider)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteen, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataThirteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
