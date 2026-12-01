pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct RegisteredServicesPrivateRequest {
    #[serde(default)]
    pub args: RegisteredServicesPrivateRequestArgs,
}

impl RegisteredServicesPrivateRequest {
    pub fn builder() -> RegisteredServicesPrivateRequestBuilder {
        <RegisteredServicesPrivateRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct RegisteredServicesPrivateRequestBuilder {
    args: Option<RegisteredServicesPrivateRequestArgs>,
}

impl RegisteredServicesPrivateRequestBuilder {
    pub fn args(mut self, value: RegisteredServicesPrivateRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`RegisteredServicesPrivateRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](RegisteredServicesPrivateRequestBuilder::args)
    pub fn build(self) -> Result<RegisteredServicesPrivateRequest, BuildError> {
        Ok(RegisteredServicesPrivateRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

