pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProblemQuestionsResponseQuestionsItem {
    #[serde(rename = "askId")]
    #[serde(default)]
    pub ask_id: String,
    #[serde(default)]
    pub question: String,
    #[serde(rename = "actionKind")]
    pub action_kind: ProblemQuestionsResponseQuestionsItemActionKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<ProblemQuestionsResponseQuestionsItemStatus>,
    #[serde(rename = "askedAt")]
    #[serde(default)]
    pub asked_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rating: Option<ProblemQuestionsResponseQuestionsItemRating>,
}

impl ProblemQuestionsResponseQuestionsItem {
    pub fn builder() -> ProblemQuestionsResponseQuestionsItemBuilder {
        <ProblemQuestionsResponseQuestionsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemQuestionsResponseQuestionsItemBuilder {
    ask_id: Option<String>,
    question: Option<String>,
    action_kind: Option<ProblemQuestionsResponseQuestionsItemActionKind>,
    status: Option<ProblemQuestionsResponseQuestionsItemStatus>,
    asked_at: Option<i64>,
    rating: Option<ProblemQuestionsResponseQuestionsItemRating>,
}

impl ProblemQuestionsResponseQuestionsItemBuilder {
    pub fn ask_id(mut self, value: impl Into<String>) -> Self {
        self.ask_id = Some(value.into());
        self
    }

    pub fn question(mut self, value: impl Into<String>) -> Self {
        self.question = Some(value.into());
        self
    }

    pub fn action_kind(mut self, value: ProblemQuestionsResponseQuestionsItemActionKind) -> Self {
        self.action_kind = Some(value);
        self
    }

    pub fn status(mut self, value: ProblemQuestionsResponseQuestionsItemStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn asked_at(mut self, value: i64) -> Self {
        self.asked_at = Some(value);
        self
    }

    pub fn rating(mut self, value: ProblemQuestionsResponseQuestionsItemRating) -> Self {
        self.rating = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProblemQuestionsResponseQuestionsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ask_id`](ProblemQuestionsResponseQuestionsItemBuilder::ask_id)
    /// - [`question`](ProblemQuestionsResponseQuestionsItemBuilder::question)
    /// - [`action_kind`](ProblemQuestionsResponseQuestionsItemBuilder::action_kind)
    /// - [`asked_at`](ProblemQuestionsResponseQuestionsItemBuilder::asked_at)
    pub fn build(self) -> Result<ProblemQuestionsResponseQuestionsItem, BuildError> {
        Ok(ProblemQuestionsResponseQuestionsItem {
            ask_id: self.ask_id.ok_or_else(|| BuildError::missing_field("ask_id"))?,
            question: self.question.ok_or_else(|| BuildError::missing_field("question"))?,
            action_kind: self.action_kind.ok_or_else(|| BuildError::missing_field("action_kind"))?,
            status: self.status,
            asked_at: self.asked_at.ok_or_else(|| BuildError::missing_field("asked_at"))?,
            rating: self.rating,
        })
    }
}
