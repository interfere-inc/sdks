pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SubmitAskRatingResponse {
    #[serde(default)]
    pub success: String,
}

impl SubmitAskRatingResponse {
    pub fn builder() -> SubmitAskRatingResponseBuilder {
        <SubmitAskRatingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitAskRatingResponseBuilder {
    success: Option<String>,
}

impl SubmitAskRatingResponseBuilder {
    pub fn success(mut self, value: impl Into<String>) -> Self {
        self.success = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitAskRatingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](SubmitAskRatingResponseBuilder::success)
    pub fn build(self) -> Result<SubmitAskRatingResponse, BuildError> {
        Ok(SubmitAskRatingResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
