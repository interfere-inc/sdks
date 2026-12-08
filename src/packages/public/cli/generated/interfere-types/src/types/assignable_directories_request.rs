pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AssignableDirectoriesRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl AssignableDirectoriesRequest {
    pub fn builder() -> AssignableDirectoriesRequestBuilder {
        <AssignableDirectoriesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssignableDirectoriesRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl AssignableDirectoriesRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssignableDirectoriesRequest`].
    pub fn build(self) -> Result<AssignableDirectoriesRequest, BuildError> {
        Ok(AssignableDirectoriesRequest {
            args: self.args,
        })
    }
}

