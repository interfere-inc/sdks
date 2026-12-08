pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAttioTierFieldRequest {
    #[serde(rename = "tierField")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier_field: Option<UpdateAttioTierFieldRequestTierField>,
}

impl UpdateAttioTierFieldRequest {
    pub fn builder() -> UpdateAttioTierFieldRequestBuilder {
        <UpdateAttioTierFieldRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAttioTierFieldRequestBuilder {
    tier_field: Option<UpdateAttioTierFieldRequestTierField>,
}

impl UpdateAttioTierFieldRequestBuilder {
    pub fn tier_field(mut self, value: UpdateAttioTierFieldRequestTierField) -> Self {
        self.tier_field = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAttioTierFieldRequest`].
    pub fn build(self) -> Result<UpdateAttioTierFieldRequest, BuildError> {
        Ok(UpdateAttioTierFieldRequest {
            tier_field: self.tier_field,
        })
    }
}

