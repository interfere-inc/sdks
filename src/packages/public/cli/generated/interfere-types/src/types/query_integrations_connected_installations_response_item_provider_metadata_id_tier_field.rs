pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierField {
    pub object: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldObject,
    #[serde(rename = "attributeId")]
    #[serde(default)]
    pub attribute_id: String,
    #[serde(rename = "attributeSlug")]
    #[serde(default)]
    pub attribute_slug: String,
    #[serde(rename = "attributeType")]
    pub attribute_type: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldAttributeType,
    #[serde(rename = "attributeTitle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute_title: Option<String>,
    #[serde(rename = "objectPluralName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_plural_name: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierField {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldBuilder {
    object: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldObject>,
    attribute_id: Option<String>,
    attribute_slug: Option<String>,
    attribute_type: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldAttributeType>,
    attribute_title: Option<String>,
    object_plural_name: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldBuilder {
    pub fn object(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldObject) -> Self {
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

    pub fn attribute_type(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldAttributeType) -> Self {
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

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`object`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldBuilder::object)
    /// - [`attribute_id`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldBuilder::attribute_id)
    /// - [`attribute_slug`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldBuilder::attribute_slug)
    /// - [`attribute_type`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierFieldBuilder::attribute_type)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierField, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataIdTierField {
            object: self.object.ok_or_else(|| BuildError::missing_field("object"))?,
            attribute_id: self.attribute_id.ok_or_else(|| BuildError::missing_field("attribute_id"))?,
            attribute_slug: self.attribute_slug.ok_or_else(|| BuildError::missing_field("attribute_slug"))?,
            attribute_type: self.attribute_type.ok_or_else(|| BuildError::missing_field("attribute_type"))?,
            attribute_title: self.attribute_title,
            object_plural_name: self.object_plural_name,
        })
    }
}
