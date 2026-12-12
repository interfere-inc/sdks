pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrl {
    pub provider: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlProvider,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "workspaceName")]
    #[serde(default)]
    pub workspace_name: String,
    #[serde(rename = "workspaceSlug")]
    #[serde(default)]
    pub workspace_slug: String,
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
    #[serde(rename = "workspaceLogoUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workspace_logo_url: Option<String>,
    #[serde(rename = "tierField")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier_field: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlTierField>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrl {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder {
    provider: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlProvider>,
    id: Option<String>,
    workspace_name: Option<String>,
    workspace_slug: Option<String>,
    scopes: Option<Vec<String>>,
    oauth_scopes: Option<Vec<String>>,
    installed_at: Option<i64>,
    installation_url: Option<String>,
    workspace_logo_url: Option<String>,
    tier_field: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlTierField>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder {
    pub fn provider(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn workspace_name(mut self, value: impl Into<String>) -> Self {
        self.workspace_name = Some(value.into());
        self
    }

    pub fn workspace_slug(mut self, value: impl Into<String>) -> Self {
        self.workspace_slug = Some(value.into());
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

    pub fn workspace_logo_url(mut self, value: impl Into<String>) -> Self {
        self.workspace_logo_url = Some(value.into());
        self
    }

    pub fn tier_field(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlTierField) -> Self {
        self.tier_field = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrl`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder::provider)
    /// - [`id`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder::id)
    /// - [`workspace_name`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder::workspace_name)
    /// - [`workspace_slug`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder::workspace_slug)
    /// - [`scopes`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrlBuilder::scopes)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrl, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataWorkspaceLogoUrl {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            workspace_name: self.workspace_name.ok_or_else(|| BuildError::missing_field("workspace_name"))?,
            workspace_slug: self.workspace_slug.ok_or_else(|| BuildError::missing_field("workspace_slug"))?,
            scopes: self.scopes.ok_or_else(|| BuildError::missing_field("scopes"))?,
            oauth_scopes: self.oauth_scopes,
            installed_at: self.installed_at,
            installation_url: self.installation_url,
            workspace_logo_url: self.workspace_logo_url,
            tier_field: self.tier_field,
        })
    }
}
