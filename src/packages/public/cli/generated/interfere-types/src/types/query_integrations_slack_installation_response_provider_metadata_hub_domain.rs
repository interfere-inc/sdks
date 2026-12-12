pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomain {
    pub provider: QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainProvider,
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
    pub tier_field: Option<QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierField>,
}

impl QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomain {
    pub fn builder() -> QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainBuilder {
        <QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainBuilder {
    provider: Option<QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainProvider>,
    id: Option<String>,
    hub_domain: Option<String>,
    scopes: Option<Vec<String>>,
    oauth_scopes: Option<Vec<String>>,
    installed_at: Option<i64>,
    installation_url: Option<String>,
    tier_field: Option<QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierField>,
}

impl QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainBuilder {
    pub fn provider(mut self, value: QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainProvider) -> Self {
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

    pub fn tier_field(mut self, value: QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierField) -> Self {
        self.tier_field = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomain`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainBuilder::provider)
    /// - [`id`](QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainBuilder::id)
    /// - [`hub_domain`](QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainBuilder::hub_domain)
    /// - [`scopes`](QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainBuilder::scopes)
    pub fn build(self) -> Result<QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomain, BuildError> {
        Ok(QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomain {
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
