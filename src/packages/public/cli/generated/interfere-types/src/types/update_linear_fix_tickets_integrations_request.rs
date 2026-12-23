pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateLinearFixTicketsIntegrationsRequest {
    #[serde(default)]
    pub args: UpdateLinearFixTicketsIntegrationsRequestArgs,
}

impl UpdateLinearFixTicketsIntegrationsRequest {
    pub fn builder() -> UpdateLinearFixTicketsIntegrationsRequestBuilder {
        <UpdateLinearFixTicketsIntegrationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateLinearFixTicketsIntegrationsRequestBuilder {
    args: Option<UpdateLinearFixTicketsIntegrationsRequestArgs>,
}

impl UpdateLinearFixTicketsIntegrationsRequestBuilder {
    pub fn args(mut self, value: UpdateLinearFixTicketsIntegrationsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateLinearFixTicketsIntegrationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](UpdateLinearFixTicketsIntegrationsRequestBuilder::args)
    pub fn build(self) -> Result<UpdateLinearFixTicketsIntegrationsRequest, BuildError> {
        Ok(UpdateLinearFixTicketsIntegrationsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

