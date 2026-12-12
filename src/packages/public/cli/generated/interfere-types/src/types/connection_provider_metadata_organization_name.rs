pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConnectionProviderMetadataOrganizationName {
    pub provider: ConnectionProviderMetadataOrganizationNameProvider,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "organizationName")]
    #[serde(default)]
    pub organization_name: String,
    pub region: ConnectionProviderMetadataOrganizationNameRegion,
    #[serde(rename = "installedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installed_at: Option<i64>,
    #[serde(rename = "installationUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub installation_url: Option<String>,
}

impl ConnectionProviderMetadataOrganizationName {
    pub fn builder() -> ConnectionProviderMetadataOrganizationNameBuilder {
        <ConnectionProviderMetadataOrganizationNameBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataOrganizationNameBuilder {
    provider: Option<ConnectionProviderMetadataOrganizationNameProvider>,
    id: Option<String>,
    organization_name: Option<String>,
    region: Option<ConnectionProviderMetadataOrganizationNameRegion>,
    installed_at: Option<i64>,
    installation_url: Option<String>,
}

impl ConnectionProviderMetadataOrganizationNameBuilder {
    pub fn provider(mut self, value: ConnectionProviderMetadataOrganizationNameProvider) -> Self {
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

    pub fn region(mut self, value: ConnectionProviderMetadataOrganizationNameRegion) -> Self {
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

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataOrganizationName`].
    /// This method will fail if any of the following fields are not set:
    /// - [`provider`](ConnectionProviderMetadataOrganizationNameBuilder::provider)
    /// - [`id`](ConnectionProviderMetadataOrganizationNameBuilder::id)
    /// - [`organization_name`](ConnectionProviderMetadataOrganizationNameBuilder::organization_name)
    /// - [`region`](ConnectionProviderMetadataOrganizationNameBuilder::region)
    pub fn build(self) -> Result<ConnectionProviderMetadataOrganizationName, BuildError> {
        Ok(ConnectionProviderMetadataOrganizationName {
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            organization_name: self.organization_name.ok_or_else(|| BuildError::missing_field("organization_name"))?,
            region: self.region.ok_or_else(|| BuildError::missing_field("region"))?,
            installed_at: self.installed_at,
            installation_url: self.installation_url,
        })
    }
}
