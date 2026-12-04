pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SubmitAskRatingRequest {
    #[serde(rename = "askId")]
    #[serde(default)]
    pub ask_id: String,
    pub rating: SubmitAskRatingRequestRating,
    /// Thumbs down only: cannot_provide, not_relevant, asked_too_late, unclear_question.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasons: Option<Vec<SubmitAskRatingRequestReasonsItem>>,
    /// Thumbs down only: optional free-text detail, at most 1000 characters.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

impl SubmitAskRatingRequest {
    pub fn builder() -> SubmitAskRatingRequestBuilder {
        <SubmitAskRatingRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SubmitAskRatingRequestBuilder {
    ask_id: Option<String>,
    rating: Option<SubmitAskRatingRequestRating>,
    reasons: Option<Vec<SubmitAskRatingRequestReasonsItem>>,
    comment: Option<String>,
}

impl SubmitAskRatingRequestBuilder {
    pub fn ask_id(mut self, value: impl Into<String>) -> Self {
        self.ask_id = Some(value.into());
        self
    }

    pub fn rating(mut self, value: SubmitAskRatingRequestRating) -> Self {
        self.rating = Some(value);
        self
    }

    pub fn reasons(mut self, value: Vec<SubmitAskRatingRequestReasonsItem>) -> Self {
        self.reasons = Some(value);
        self
    }

    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.comment = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SubmitAskRatingRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ask_id`](SubmitAskRatingRequestBuilder::ask_id)
    /// - [`rating`](SubmitAskRatingRequestBuilder::rating)
    pub fn build(self) -> Result<SubmitAskRatingRequest, BuildError> {
        Ok(SubmitAskRatingRequest {
            ask_id: self.ask_id.ok_or_else(|| BuildError::missing_field("ask_id"))?,
            rating: self.rating.ok_or_else(|| BuildError::missing_field("rating"))?,
            reasons: self.reasons,
            comment: self.comment,
        })
    }
}

