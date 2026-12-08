pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListAttioTierFieldOptionsResponseObjectsItemAttributesItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub title: String,
    pub r#type: ListAttioTierFieldOptionsResponseObjectsItemAttributesItemType,
}

impl ListAttioTierFieldOptionsResponseObjectsItemAttributesItem {
    pub fn builder() -> ListAttioTierFieldOptionsResponseObjectsItemAttributesItemBuilder {
        <ListAttioTierFieldOptionsResponseObjectsItemAttributesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAttioTierFieldOptionsResponseObjectsItemAttributesItemBuilder {
    id: Option<String>,
    slug: Option<String>,
    title: Option<String>,
    r#type: Option<ListAttioTierFieldOptionsResponseObjectsItemAttributesItemType>,
}

impl ListAttioTierFieldOptionsResponseObjectsItemAttributesItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: ListAttioTierFieldOptionsResponseObjectsItemAttributesItemType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAttioTierFieldOptionsResponseObjectsItemAttributesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ListAttioTierFieldOptionsResponseObjectsItemAttributesItemBuilder::id)
    /// - [`slug`](ListAttioTierFieldOptionsResponseObjectsItemAttributesItemBuilder::slug)
    /// - [`title`](ListAttioTierFieldOptionsResponseObjectsItemAttributesItemBuilder::title)
    /// - [`r#type`](ListAttioTierFieldOptionsResponseObjectsItemAttributesItemBuilder::r#type)
    pub fn build(self) -> Result<ListAttioTierFieldOptionsResponseObjectsItemAttributesItem, BuildError> {
        Ok(ListAttioTierFieldOptionsResponseObjectsItemAttributesItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            slug: self.slug.ok_or_else(|| BuildError::missing_field("slug"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
