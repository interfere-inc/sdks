pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierField {
    #[serde(rename = "propertyName")]
    #[serde(default)]
    pub property_name: String,
    #[serde(rename = "propertyLabel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property_label: Option<String>,
}

impl QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierField {
    pub fn builder() -> QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierFieldBuilder {
        <QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierFieldBuilder {
    property_name: Option<String>,
    property_label: Option<String>,
}

impl QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierFieldBuilder {
    pub fn property_name(mut self, value: impl Into<String>) -> Self {
        self.property_name = Some(value.into());
        self
    }

    pub fn property_label(mut self, value: impl Into<String>) -> Self {
        self.property_label = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`property_name`](QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierFieldBuilder::property_name)
    pub fn build(self) -> Result<QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierField, BuildError> {
        Ok(QueryIntegrationsSlackInstallationResponseProviderMetadataHubDomainTierField {
            property_name: self.property_name.ok_or_else(|| BuildError::missing_field("property_name"))?,
            property_label: self.property_label,
        })
    }
}
