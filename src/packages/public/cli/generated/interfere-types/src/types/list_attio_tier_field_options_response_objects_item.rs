pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ListAttioTierFieldOptionsResponseObjectsItem {
    pub object: ListAttioTierFieldOptionsResponseObjectsItemObject,
    #[serde(rename = "pluralNoun")]
    #[serde(default)]
    pub plural_noun: String,
    #[serde(default)]
    pub attributes: Vec<ListAttioTierFieldOptionsResponseObjectsItemAttributesItem>,
}

impl ListAttioTierFieldOptionsResponseObjectsItem {
    pub fn builder() -> ListAttioTierFieldOptionsResponseObjectsItemBuilder {
        <ListAttioTierFieldOptionsResponseObjectsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAttioTierFieldOptionsResponseObjectsItemBuilder {
    object: Option<ListAttioTierFieldOptionsResponseObjectsItemObject>,
    plural_noun: Option<String>,
    attributes: Option<Vec<ListAttioTierFieldOptionsResponseObjectsItemAttributesItem>>,
}

impl ListAttioTierFieldOptionsResponseObjectsItemBuilder {
    pub fn object(mut self, value: ListAttioTierFieldOptionsResponseObjectsItemObject) -> Self {
        self.object = Some(value);
        self
    }

    pub fn plural_noun(mut self, value: impl Into<String>) -> Self {
        self.plural_noun = Some(value.into());
        self
    }

    pub fn attributes(mut self, value: Vec<ListAttioTierFieldOptionsResponseObjectsItemAttributesItem>) -> Self {
        self.attributes = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAttioTierFieldOptionsResponseObjectsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`object`](ListAttioTierFieldOptionsResponseObjectsItemBuilder::object)
    /// - [`plural_noun`](ListAttioTierFieldOptionsResponseObjectsItemBuilder::plural_noun)
    /// - [`attributes`](ListAttioTierFieldOptionsResponseObjectsItemBuilder::attributes)
    pub fn build(self) -> Result<ListAttioTierFieldOptionsResponseObjectsItem, BuildError> {
        Ok(ListAttioTierFieldOptionsResponseObjectsItem {
            object: self.object.ok_or_else(|| BuildError::missing_field("object"))?,
            plural_noun: self.plural_noun.ok_or_else(|| BuildError::missing_field("plural_noun"))?,
            attributes: self.attributes.ok_or_else(|| BuildError::missing_field("attributes"))?,
        })
    }
}
