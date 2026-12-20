pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataThirteen {
    pub provider: QueryIntegrationsInstallationsResponseItemProviderMetadataThirteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataThirteen {
    pub fn builder() -> QueryIntegrationsInstallationsResponseItemProviderMetadataThirteenBuilder {
        <QueryIntegrationsInstallationsResponseItemProviderMetadataThirteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataThirteenBuilder {
    provider: Option<QueryIntegrationsInstallationsResponseItemProviderMetadataThirteenProvider>,
    installation_url: Option<String>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataThirteenBuilder {
    pub fn provider(mut self, value: QueryIntegrationsInstallationsResponseItemProviderMetadataThirteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsInstallationsResponseItemProviderMetadataThirteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsInstallationsResponseItemProviderMetadataThirteenBuilder::provider)
    pub fn build(self) -> Result<QueryIntegrationsInstallationsResponseItemProviderMetadataThirteen, BuildError> {
        Ok(QueryIntegrationsInstallationsResponseItemProviderMetadataThirteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
