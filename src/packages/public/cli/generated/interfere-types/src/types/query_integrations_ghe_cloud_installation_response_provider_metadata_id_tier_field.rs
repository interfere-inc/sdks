pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierField {
    pub object: QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldObject,
    #[serde(rename = "attributeId")]
    #[serde(default)]
    pub attribute_id: String,
    #[serde(rename = "attributeSlug")]
    #[serde(default)]
    pub attribute_slug: String,
    #[serde(rename = "attributeType")]
    pub attribute_type: QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldAttributeType,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierField {
    pub fn builder() -> QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldBuilder {
        <QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldBuilder {
    object: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldObject>,
    attribute_id: Option<String>,
    attribute_slug: Option<String>,
    attribute_type: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldAttributeType>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldBuilder {
    pub fn object(mut self, value: QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn attribute_id(mut self, value: impl Into<String>) -> Self {
        self.attribute_id = Some(value.into());
        self
    }

    pub fn attribute_slug(mut self, value: impl Into<String>) -> Self {
        self.attribute_slug = Some(value.into());
        self
    }

    pub fn attribute_type(mut self, value: QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldAttributeType) -> Self {
        self.attribute_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`object`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldBuilder::object)
    /// - [`attribute_id`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldBuilder::attribute_id)
    /// - [`attribute_slug`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldBuilder::attribute_slug)
    /// - [`attribute_type`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierFieldBuilder::attribute_type)
    pub fn build(self) -> Result<QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierField, BuildError> {
        Ok(QueryIntegrationsGheCloudInstallationResponseProviderMetadataIdTierField {
            object: self.object.ok_or_else(|| BuildError::missing_field("object"))?,
            attribute_id: self.attribute_id.ok_or_else(|| BuildError::missing_field("attribute_id"))?,
            attribute_slug: self.attribute_slug.ok_or_else(|| BuildError::missing_field("attribute_slug"))?,
            attribute_type: self.attribute_type.ok_or_else(|| BuildError::missing_field("attribute_type"))?,
        })
    }
}
