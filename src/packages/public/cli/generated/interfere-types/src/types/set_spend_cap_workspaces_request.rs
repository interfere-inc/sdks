pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SetSpendCapWorkspacesRequest {
    pub args: SetSpendCapWorkspacesRequestArgs,
}

impl SetSpendCapWorkspacesRequest {
    pub fn builder() -> SetSpendCapWorkspacesRequestBuilder {
        <SetSpendCapWorkspacesRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetSpendCapWorkspacesRequestBuilder {
    args: Option<SetSpendCapWorkspacesRequestArgs>,
}

impl SetSpendCapWorkspacesRequestBuilder {
    pub fn args(mut self, value: SetSpendCapWorkspacesRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetSpendCapWorkspacesRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](SetSpendCapWorkspacesRequestBuilder::args)
    pub fn build(self) -> Result<SetSpendCapWorkspacesRequest, BuildError> {
        Ok(SetSpendCapWorkspacesRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

