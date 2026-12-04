pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ProblemQuestionsResponse {
    #[serde(default)]
    pub questions: Vec<ProblemQuestionsResponseQuestionsItem>,
}

impl ProblemQuestionsResponse {
    pub fn builder() -> ProblemQuestionsResponseBuilder {
        <ProblemQuestionsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemQuestionsResponseBuilder {
    questions: Option<Vec<ProblemQuestionsResponseQuestionsItem>>,
}

impl ProblemQuestionsResponseBuilder {
    pub fn questions(mut self, value: Vec<ProblemQuestionsResponseQuestionsItem>) -> Self {
        self.questions = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ProblemQuestionsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`questions`](ProblemQuestionsResponseBuilder::questions)
    pub fn build(self) -> Result<ProblemQuestionsResponse, BuildError> {
        Ok(ProblemQuestionsResponse {
            questions: self.questions.ok_or_else(|| BuildError::missing_field("questions"))?,
        })
    }
}
