pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ConnectionProviderMetadataTierFieldTierField {
    pub object: ConnectionProviderMetadataTierFieldTierFieldObject,
    #[serde(rename = "attributeId")]
    #[serde(default)]
    pub attribute_id: String,
    #[serde(rename = "attributeSlug")]
    #[serde(default)]
    pub attribute_slug: String,
    #[serde(rename = "attributeType")]
    pub attribute_type: ConnectionProviderMetadataTierFieldTierFieldAttributeType,
    #[serde(rename = "attributeTitle")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attribute_title: Option<String>,
    #[serde(rename = "objectPluralName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub object_plural_name: Option<String>,
}

impl ConnectionProviderMetadataTierFieldTierField {
    pub fn builder() -> ConnectionProviderMetadataTierFieldTierFieldBuilder {
        <ConnectionProviderMetadataTierFieldTierFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataTierFieldTierFieldBuilder {
    object: Option<ConnectionProviderMetadataTierFieldTierFieldObject>,
    attribute_id: Option<String>,
    attribute_slug: Option<String>,
    attribute_type: Option<ConnectionProviderMetadataTierFieldTierFieldAttributeType>,
    attribute_title: Option<String>,
    object_plural_name: Option<String>,
}

impl ConnectionProviderMetadataTierFieldTierFieldBuilder {
    pub fn object(mut self, value: ConnectionProviderMetadataTierFieldTierFieldObject) -> Self {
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

    pub fn attribute_type(mut self, value: ConnectionProviderMetadataTierFieldTierFieldAttributeType) -> Self {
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

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataTierFieldTierField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`object`](ConnectionProviderMetadataTierFieldTierFieldBuilder::object)
    /// - [`attribute_id`](ConnectionProviderMetadataTierFieldTierFieldBuilder::attribute_id)
    /// - [`attribute_slug`](ConnectionProviderMetadataTierFieldTierFieldBuilder::attribute_slug)
    /// - [`attribute_type`](ConnectionProviderMetadataTierFieldTierFieldBuilder::attribute_type)
    pub fn build(self) -> Result<ConnectionProviderMetadataTierFieldTierField, BuildError> {
        Ok(ConnectionProviderMetadataTierFieldTierField {
            object: self.object.ok_or_else(|| BuildError::missing_field("object"))?,
            attribute_id: self.attribute_id.ok_or_else(|| BuildError::missing_field("attribute_id"))?,
            attribute_slug: self.attribute_slug.ok_or_else(|| BuildError::missing_field("attribute_slug"))?,
            attribute_type: self.attribute_type.ok_or_else(|| BuildError::missing_field("attribute_type"))?,
            attribute_title: self.attribute_title,
            object_plural_name: self.object_plural_name,
        })
    }
}
