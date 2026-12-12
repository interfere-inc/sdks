pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListHubspotTierFieldOptionsResponsePropertiesItem {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub options: Vec<ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItem>,
}

impl ListHubspotTierFieldOptionsResponsePropertiesItem {
    pub fn builder() -> ListHubspotTierFieldOptionsResponsePropertiesItemBuilder {
        <ListHubspotTierFieldOptionsResponsePropertiesItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListHubspotTierFieldOptionsResponsePropertiesItemBuilder {
    name: Option<String>,
    label: Option<String>,
    options: Option<Vec<ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItem>>,
}

impl ListHubspotTierFieldOptionsResponsePropertiesItemBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn options(mut self, value: Vec<ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItem>) -> Self {
        self.options = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListHubspotTierFieldOptionsResponsePropertiesItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](ListHubspotTierFieldOptionsResponsePropertiesItemBuilder::name)
    /// - [`label`](ListHubspotTierFieldOptionsResponsePropertiesItemBuilder::label)
    /// - [`options`](ListHubspotTierFieldOptionsResponsePropertiesItemBuilder::options)
    pub fn build(self) -> Result<ListHubspotTierFieldOptionsResponsePropertiesItem, BuildError> {
        Ok(ListHubspotTierFieldOptionsResponsePropertiesItem {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            label: self.label.ok_or_else(|| BuildError::missing_field("label"))?,
            options: self.options.ok_or_else(|| BuildError::missing_field("options"))?,
        })
    }
}
