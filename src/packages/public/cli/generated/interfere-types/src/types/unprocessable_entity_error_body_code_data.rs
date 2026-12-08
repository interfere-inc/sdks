pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UnprocessableEntityErrorBodyCodeData {
    #[serde(default)]
    pub reason: String,
}

impl UnprocessableEntityErrorBodyCodeData {
    pub fn builder() -> UnprocessableEntityErrorBodyCodeDataBuilder {
        <UnprocessableEntityErrorBodyCodeDataBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UnprocessableEntityErrorBodyCodeDataBuilder {
    reason: Option<String>,
}

impl UnprocessableEntityErrorBodyCodeDataBuilder {
    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`UnprocessableEntityErrorBodyCodeData`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](UnprocessableEntityErrorBodyCodeDataBuilder::reason)
    pub fn build(self) -> Result<UnprocessableEntityErrorBodyCodeData, BuildError> {
        Ok(UnprocessableEntityErrorBodyCodeData {
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
