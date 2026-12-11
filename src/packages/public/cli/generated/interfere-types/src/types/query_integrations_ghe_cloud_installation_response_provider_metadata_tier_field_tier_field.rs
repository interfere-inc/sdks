pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierField {
    pub object: QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldObject,
    #[serde(rename = "attributeId")]
    #[serde(default)]
    pub attribute_id: String,
    #[serde(rename = "attributeSlug")]
    #[serde(default)]
    pub attribute_slug: String,
    #[serde(rename = "attributeType")]
    pub attribute_type: QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldAttributeType,
    #[serde(rename = "attributeTitle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute_title: Option<String>,
    #[serde(rename = "objectPluralName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_plural_name: Option<String>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierField {
    pub fn builder() -> QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldBuilder {
        <QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldBuilder {
    object: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldObject>,
    attribute_id: Option<String>,
    attribute_slug: Option<String>,
    attribute_type: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldAttributeType>,
    attribute_title: Option<String>,
    object_plural_name: Option<String>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldBuilder {
    pub fn object(mut self, value: QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldObject) -> Self {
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

    pub fn attribute_type(mut self, value: QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldAttributeType) -> Self {
        self.attribute_type = Some(value);
        self
    }

    pub fn attribute_title(mut self, value: impl Into<String>) -> Self {
        self.attribute_title = Some(value.into());
        self
    }

    pub fn object_plural_name(mut self, value: impl Into<String>) -> Self {
        self.object_plural_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`object`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldBuilder::object)
    /// - [`attribute_id`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldBuilder::attribute_id)
    /// - [`attribute_slug`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldBuilder::attribute_slug)
    /// - [`attribute_type`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierFieldBuilder::attribute_type)
    pub fn build(self) -> Result<QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierField, BuildError> {
        Ok(QueryIntegrationsGheCloudInstallationResponseProviderMetadataTierFieldTierField {
            object: self.object.ok_or_else(|| BuildError::missing_field("object"))?,
            attribute_id: self.attribute_id.ok_or_else(|| BuildError::missing_field("attribute_id"))?,
            attribute_slug: self.attribute_slug.ok_or_else(|| BuildError::missing_field("attribute_slug"))?,
            attribute_type: self.attribute_type.ok_or_else(|| BuildError::missing_field("attribute_type"))?,
            attribute_title: self.attribute_title,
            object_plural_name: self.object_plural_name,
        })
    }
}
