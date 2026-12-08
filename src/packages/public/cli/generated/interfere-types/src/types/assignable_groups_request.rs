pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AssignableGroupsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl AssignableGroupsRequest {
    pub fn builder() -> AssignableGroupsRequestBuilder {
        <AssignableGroupsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssignableGroupsRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl AssignableGroupsRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssignableGroupsRequest`].
    pub fn build(self) -> Result<AssignableGroupsRequest, BuildError> {
        Ok(AssignableGroupsRequest {
            args: self.args,
        })
    }
}

