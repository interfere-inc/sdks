pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AssignableUsersRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl AssignableUsersRequest {
    pub fn builder() -> AssignableUsersRequestBuilder {
        <AssignableUsersRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssignableUsersRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl AssignableUsersRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssignableUsersRequest`].
    pub fn build(self) -> Result<AssignableUsersRequest, BuildError> {
        Ok(AssignableUsersRequest {
            args: self.args,
        })
    }
}

