pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct AssignableGroupsRequest2 {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl AssignableGroupsRequest2 {
    pub fn builder() -> AssignableGroupsRequest2Builder {
        <AssignableGroupsRequest2Builder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AssignableGroupsRequest2Builder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl AssignableGroupsRequest2Builder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AssignableGroupsRequest2`].
    pub fn build(self) -> Result<AssignableGroupsRequest2, BuildError> {
        Ok(AssignableGroupsRequest2 {
            args: self.args,
        })
    }
}

