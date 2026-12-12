pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierField {
    #[serde(rename = "propertyName")]
    #[serde(default)]
    pub property_name: String,
    #[serde(rename = "propertyLabel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property_label: Option<String>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierField {
    pub fn builder() -> QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierFieldBuilder {
        <QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierFieldBuilder {
    property_name: Option<String>,
    property_label: Option<String>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierFieldBuilder {
    pub fn property_name(mut self, value: impl Into<String>) -> Self {
        self.property_name = Some(value.into());
        self
    }

    pub fn property_label(mut self, value: impl Into<String>) -> Self {
        self.property_label = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`property_name`](QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierFieldBuilder::property_name)
    pub fn build(self) -> Result<QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierField, BuildError> {
        Ok(QueryIntegrationsInstallationsResponseItemProviderMetadataHubDomainTierField {
            property_name: self.property_name.ok_or_else(|| BuildError::missing_field("property_name"))?,
            property_label: self.property_label,
        })
    }
}
