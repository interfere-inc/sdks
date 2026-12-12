pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierField {
    #[serde(rename = "propertyName")]
    #[serde(default)]
    pub property_name: String,
    #[serde(rename = "propertyLabel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property_label: Option<String>,
}

impl QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierField {
    pub fn builder() -> QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierFieldBuilder {
        <QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierFieldBuilder {
    property_name: Option<String>,
    property_label: Option<String>,
}

impl QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierFieldBuilder {
    pub fn property_name(mut self, value: impl Into<String>) -> Self {
        self.property_name = Some(value.into());
        self
    }

    pub fn property_label(mut self, value: impl Into<String>) -> Self {
        self.property_label = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`property_name`](QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierFieldBuilder::property_name)
    pub fn build(self) -> Result<QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierField, BuildError> {
        Ok(QueryIntegrationsCloudflareInstallationResponseProviderMetadataHubDomainTierField {
            property_name: self.property_name.ok_or_else(|| BuildError::missing_field("property_name"))?,
            property_label: self.property_label,
        })
    }
}
