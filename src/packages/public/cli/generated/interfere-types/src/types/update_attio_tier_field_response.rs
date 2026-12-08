pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAttioTierFieldResponse {
    #[serde(rename = "tierField")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier_field: Option<UpdateAttioTierFieldResponseTierField>,
}

impl UpdateAttioTierFieldResponse {
    pub fn builder() -> UpdateAttioTierFieldResponseBuilder {
        <UpdateAttioTierFieldResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAttioTierFieldResponseBuilder {
    tier_field: Option<UpdateAttioTierFieldResponseTierField>,
}

impl UpdateAttioTierFieldResponseBuilder {
    pub fn tier_field(mut self, value: UpdateAttioTierFieldResponseTierField) -> Self {
        self.tier_field = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAttioTierFieldResponse`].
    pub fn build(self) -> Result<UpdateAttioTierFieldResponse, BuildError> {
        Ok(UpdateAttioTierFieldResponse {
            tier_field: self.tier_field,
        })
    }
}
