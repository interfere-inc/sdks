pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataFifteen {
    pub provider: QueryIntegrationsInstallationsResponseItemProviderMetadataFifteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataFifteen {
    pub fn builder() -> QueryIntegrationsInstallationsResponseItemProviderMetadataFifteenBuilder {
        <QueryIntegrationsInstallationsResponseItemProviderMetadataFifteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataFifteenBuilder {
    provider: Option<QueryIntegrationsInstallationsResponseItemProviderMetadataFifteenProvider>,
    installation_url: Option<String>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataFifteenBuilder {
    pub fn provider(mut self, value: QueryIntegrationsInstallationsResponseItemProviderMetadataFifteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsInstallationsResponseItemProviderMetadataFifteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsInstallationsResponseItemProviderMetadataFifteenBuilder::provider)
    pub fn build(self) -> Result<QueryIntegrationsInstallationsResponseItemProviderMetadataFifteen, BuildError> {
        Ok(QueryIntegrationsInstallationsResponseItemProviderMetadataFifteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
