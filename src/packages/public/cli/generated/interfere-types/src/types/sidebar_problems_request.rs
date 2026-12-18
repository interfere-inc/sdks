pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct SidebarProblemsRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<HashMap<String, serde_json::Value>>,
}

impl SidebarProblemsRequest {
    pub fn builder() -> SidebarProblemsRequestBuilder {
        <SidebarProblemsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SidebarProblemsRequestBuilder {
    args: Option<HashMap<String, serde_json::Value>>,
}

impl SidebarProblemsRequestBuilder {
    pub fn args(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SidebarProblemsRequest`].
    pub fn build(self) -> Result<SidebarProblemsRequest, BuildError> {
        Ok(SidebarProblemsRequest {
            args: self.args,
        })
    }
}

