pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationName {
    pub provider: QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameProvider,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "organizationName")]
    #[serde(default)]
    pub organization_name: String,
    pub region: QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameRegion,
    #[serde(rename = "installedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_at: Option<i64>,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationName {
    pub fn builder() -> QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameBuilder {
        <QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameBuilder {
    provider: Option<QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameProvider>,
    id: Option<String>,
    organization_name: Option<String>,
    region: Option<QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameRegion>,
    installed_at: Option<i64>,
    installation_url: Option<String>,
}

impl QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameBuilder {
    pub fn provider(mut self, value: QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn organization_name(mut self, value: impl Into<String>) -> Self {
        self.organization_name = Some(value.into());
        self
    }

    pub fn region(mut self, value: QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameRegion) -> Self {
        self.region = Some(value);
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

    /// Consumes the builder and constructs a [`QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationName`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameBuilder::provider)
    /// - [`id`](QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameBuilder::id)
    /// - [`organization_name`](QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameBuilder::organization_name)
    /// - [`region`](QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationNameBuilder::region)
    pub fn build(self) -> Result<QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationName, BuildError> {
        Ok(QueryIntegrationsGheServerInstallationResponseProviderMetadataOrganizationName {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            organization_name: self.organization_name.ok_or_else(|| BuildError::missing_field("organization_name"))?,
            region: self.region.ok_or_else(|| BuildError::missing_field("region"))?,
            installed_at: self.installed_at,
            installation_url: self.installation_url,
        })
    }
}
