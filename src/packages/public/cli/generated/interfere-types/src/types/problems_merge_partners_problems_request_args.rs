pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MergePartnersProblemsRequestArgs {
    #[serde(rename = "problemIds")]
    #[serde(default)]
    pub problem_ids: Vec<String>,
}

impl MergePartnersProblemsRequestArgs {
    pub fn builder() -> MergePartnersProblemsRequestArgsBuilder {
        <MergePartnersProblemsRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MergePartnersProblemsRequestArgsBuilder {
    problem_ids: Option<Vec<String>>,
}

impl MergePartnersProblemsRequestArgsBuilder {
    pub fn problem_ids(mut self, value: Vec<String>) -> Self {
        self.problem_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MergePartnersProblemsRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`problem_ids`](MergePartnersProblemsRequestArgsBuilder::problem_ids)
    pub fn build(self) -> Result<MergePartnersProblemsRequestArgs, BuildError> {
        Ok(MergePartnersProblemsRequestArgs {
            problem_ids: self.problem_ids.ok_or_else(|| BuildError::missing_field("problem_ids"))?,
        })
    }
}
