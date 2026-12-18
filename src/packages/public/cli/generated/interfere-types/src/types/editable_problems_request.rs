pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct EditableProblemsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl EditableProblemsRequest {
    pub fn builder() -> EditableProblemsRequestBuilder {
        <EditableProblemsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EditableProblemsRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl EditableProblemsRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EditableProblemsRequest`].
    pub fn build(self) -> Result<EditableProblemsRequest, BuildError> {
        Ok(EditableProblemsRequest {
            args: self.args,
        })
    }
}

