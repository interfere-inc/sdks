pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProblemQuestionsResponseQuestionsItemRating {
    pub value: ProblemQuestionsResponseQuestionsItemRatingValue,
    #[serde(default)]
    pub reasons: Vec<ProblemQuestionsResponseQuestionsItemRatingReasonsItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

impl ProblemQuestionsResponseQuestionsItemRating {
    pub fn builder() -> ProblemQuestionsResponseQuestionsItemRatingBuilder {
        <ProblemQuestionsResponseQuestionsItemRatingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemQuestionsResponseQuestionsItemRatingBuilder {
    value: Option<ProblemQuestionsResponseQuestionsItemRatingValue>,
    reasons: Option<Vec<ProblemQuestionsResponseQuestionsItemRatingReasonsItem>>,
    comment: Option<String>,
}

impl ProblemQuestionsResponseQuestionsItemRatingBuilder {
    pub fn value(mut self, value: ProblemQuestionsResponseQuestionsItemRatingValue) -> Self {
        self.value = Some(value);
        self
    }

    pub fn reasons(mut self, value: Vec<ProblemQuestionsResponseQuestionsItemRatingReasonsItem>) -> Self {
        self.reasons = Some(value);
        self
    }

    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.comment = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProblemQuestionsResponseQuestionsItemRating`].
    /// This method will fail if any of the following fields are not set:
    /// - [`value`](ProblemQuestionsResponseQuestionsItemRatingBuilder::value)
    /// - [`reasons`](ProblemQuestionsResponseQuestionsItemRatingBuilder::reasons)
    pub fn build(self) -> Result<ProblemQuestionsResponseQuestionsItemRating, BuildError> {
        Ok(ProblemQuestionsResponseQuestionsItemRating {
            value: self.value.ok_or_else(|| BuildError::missing_field("value"))?,
            reasons: self.reasons.ok_or_else(|| BuildError::missing_field("reasons"))?,
            comment: self.comment,
        })
    }
}
