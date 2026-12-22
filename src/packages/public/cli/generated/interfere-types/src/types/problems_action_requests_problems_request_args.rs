pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ActionRequestsProblemsRequestArgs {
    #[serde(rename = "requestIds")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_ids: Option<Vec<String>>,
}

impl ActionRequestsProblemsRequestArgs {
    pub fn builder() -> ActionRequestsProblemsRequestArgsBuilder {
        <ActionRequestsProblemsRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActionRequestsProblemsRequestArgsBuilder {
    request_ids: Option<Vec<String>>,
}

impl ActionRequestsProblemsRequestArgsBuilder {
    pub fn request_ids(mut self, value: Vec<String>) -> Self {
        self.request_ids = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ActionRequestsProblemsRequestArgs`].
    pub fn build(self) -> Result<ActionRequestsProblemsRequestArgs, BuildError> {
        Ok(ActionRequestsProblemsRequestArgs {
            request_ids: self.request_ids,
        })
    }
}
