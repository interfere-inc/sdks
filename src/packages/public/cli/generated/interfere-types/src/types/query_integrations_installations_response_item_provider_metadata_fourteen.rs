pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataFourteen {
    pub provider: QueryIntegrationsInstallationsResponseItemProviderMetadataFourteenProvider,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataFourteen {
    pub fn builder() -> QueryIntegrationsInstallationsResponseItemProviderMetadataFourteenBuilder {
        <QueryIntegrationsInstallationsResponseItemProviderMetadataFourteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataFourteenBuilder {
    provider: Option<QueryIntegrationsInstallationsResponseItemProviderMetadataFourteenProvider>,
    installation_url: Option<String>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataFourteenBuilder {
    pub fn provider(mut self, value: QueryIntegrationsInstallationsResponseItemProviderMetadataFourteenProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsInstallationsResponseItemProviderMetadataFourteen`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsInstallationsResponseItemProviderMetadataFourteenBuilder::provider)
    pub fn build(self) -> Result<QueryIntegrationsInstallationsResponseItemProviderMetadataFourteen, BuildError> {
        Ok(QueryIntegrationsInstallationsResponseItemProviderMetadataFourteen {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            installation_url: self.installation_url,
        })
    }
}
