pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListAttioTierFieldOptionsResponse {
    #[serde(default)]
    pub objects: Vec<ListAttioTierFieldOptionsResponseObjectsItem>,
}

impl ListAttioTierFieldOptionsResponse {
    pub fn builder() -> ListAttioTierFieldOptionsResponseBuilder {
        <ListAttioTierFieldOptionsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListAttioTierFieldOptionsResponseBuilder {
    objects: Option<Vec<ListAttioTierFieldOptionsResponseObjectsItem>>,
}

impl ListAttioTierFieldOptionsResponseBuilder {
    pub fn objects(mut self, value: Vec<ListAttioTierFieldOptionsResponseObjectsItem>) -> Self {
        self.objects = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListAttioTierFieldOptionsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`objects`](ListAttioTierFieldOptionsResponseBuilder::objects)
    pub fn build(self) -> Result<ListAttioTierFieldOptionsResponse, BuildError> {
        Ok(ListAttioTierFieldOptionsResponse {
            objects: self.objects.ok_or_else(|| BuildError::missing_field("objects"))?,
        })
    }
}
