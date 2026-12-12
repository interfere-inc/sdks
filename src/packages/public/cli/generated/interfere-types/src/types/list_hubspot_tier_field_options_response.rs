pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListHubspotTierFieldOptionsResponse {
    #[serde(default)]
    pub properties: Vec<ListHubspotTierFieldOptionsResponsePropertiesItem>,
}

impl ListHubspotTierFieldOptionsResponse {
    pub fn builder() -> ListHubspotTierFieldOptionsResponseBuilder {
        <ListHubspotTierFieldOptionsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListHubspotTierFieldOptionsResponseBuilder {
    properties: Option<Vec<ListHubspotTierFieldOptionsResponsePropertiesItem>>,
}

impl ListHubspotTierFieldOptionsResponseBuilder {
    pub fn properties(mut self, value: Vec<ListHubspotTierFieldOptionsResponsePropertiesItem>) -> Self {
        self.properties = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListHubspotTierFieldOptionsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`properties`](ListHubspotTierFieldOptionsResponseBuilder::properties)
    pub fn build(self) -> Result<ListHubspotTierFieldOptionsResponse, BuildError> {
        Ok(ListHubspotTierFieldOptionsResponse {
            properties: self.properties.ok_or_else(|| BuildError::missing_field("properties"))?,
        })
    }
}
