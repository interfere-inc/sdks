pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierField {
    pub object: QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldObject,
    #[serde(rename = "attributeId")]
    #[serde(default)]
    pub attribute_id: String,
    #[serde(rename = "attributeSlug")]
    #[serde(default)]
    pub attribute_slug: String,
    #[serde(rename = "attributeType")]
    pub attribute_type: QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldAttributeType,
}

impl QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierField {
    pub fn builder() -> QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldBuilder {
        <QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldBuilder {
    object: Option<QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldObject>,
    attribute_id: Option<String>,
    attribute_slug: Option<String>,
    attribute_type: Option<QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldAttributeType>,
}

impl QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldBuilder {
    pub fn object(mut self, value: QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldObject) -> Self {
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

    pub fn attribute_type(mut self, value: QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldAttributeType) -> Self {
        self.attribute_type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierField`].
    /// This method will fail if any of the following fields are not set:
    /// - [`object`](QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldBuilder::object)
    /// - [`attribute_id`](QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldBuilder::attribute_id)
    /// - [`attribute_slug`](QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldBuilder::attribute_slug)
    /// - [`attribute_type`](QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierFieldBuilder::attribute_type)
    pub fn build(self) -> Result<QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierField, BuildError> {
        Ok(QueryIntegrationsGheServerInstallationResponseProviderMetadataIdTierField {
            object: self.object.ok_or_else(|| BuildError::missing_field("object"))?,
            attribute_id: self.attribute_id.ok_or_else(|| BuildError::missing_field("attribute_id"))?,
            attribute_slug: self.attribute_slug.ok_or_else(|| BuildError::missing_field("attribute_slug"))?,
            attribute_type: self.attribute_type.ok_or_else(|| BuildError::missing_field("attribute_type"))?,
        })
    }
}
