pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItem {
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub label: String,
}

impl ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItem {
    pub fn builder() -> ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItemBuilder {
        <ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItemBuilder {
    value: Option<String>,
    label: Option<String>,
}

impl ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItemBuilder {
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItemBuilder::value)
    /// - [`label`](ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItemBuilder::label)
    pub fn build(self) -> Result<ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItem, BuildError> {
        Ok(ListHubspotTierFieldOptionsResponsePropertiesItemOptionsItem {
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
            label: self.label.ok_or_else(|| BuildError::missing_field("label"))?,
        })
    }
}
