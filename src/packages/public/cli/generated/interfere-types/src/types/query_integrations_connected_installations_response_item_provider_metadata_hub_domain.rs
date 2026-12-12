pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomain {
    pub provider: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainProvider,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "hubDomain")]
    #[serde(default)]
    pub hub_domain: String,
    #[serde(default)]
    pub scopes: Vec<String>,
    #[serde(rename = "oauthScopes")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_scopes: Option<Vec<String>>,
    #[serde(rename = "installedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_at: Option<i64>,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
    #[serde(rename = "tierField")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier_field: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainTierField>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomain {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainBuilder {
    provider: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainProvider>,
    id: Option<String>,
    hub_domain: Option<String>,
    scopes: Option<Vec<String>>,
    oauth_scopes: Option<Vec<String>>,
    installed_at: Option<i64>,
    installation_url: Option<String>,
    tier_field: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainTierField>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainBuilder {
    pub fn provider(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn hub_domain(mut self, value: impl Into<String>) -> Self {
        self.hub_domain = Some(value.into());
        self
    }

    pub fn scopes(mut self, value: Vec<String>) -> Self {
        self.scopes = Some(value);
        self
    }

    pub fn oauth_scopes(mut self, value: Vec<String>) -> Self {
        self.oauth_scopes = Some(value);
        self
    }

    pub fn installed_at(mut self, value: i64) -> Self {
        self.installed_at = Some(value);
        self
    }

    pub fn installation_url(mut self, value: impl Into<String>) -> Self {
        self.installation_url = Some(value.into());
        self
    }

    pub fn tier_field(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainTierField) -> Self {
        self.tier_field = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomain`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainBuilder::provider)
    /// - [`id`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainBuilder::id)
    /// - [`hub_domain`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainBuilder::hub_domain)
    /// - [`scopes`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomainBuilder::scopes)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomain, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataHubDomain {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            hub_domain: self.hub_domain.ok_or_else(|| BuildError::missing_field("hub_domain"))?,
            scopes: self.scopes.ok_or_else(|| BuildError::missing_field("scopes"))?,
            oauth_scopes: self.oauth_scopes,
            installed_at: self.installed_at,
            installation_url: self.installation_url,
            tier_field: self.tier_field,
        })
    }
}
