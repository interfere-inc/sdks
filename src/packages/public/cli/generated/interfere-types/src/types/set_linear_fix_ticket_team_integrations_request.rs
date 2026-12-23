pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetLinearFixTicketTeamIntegrationsRequest {
    #[serde(default)]
    pub args: SetLinearFixTicketTeamIntegrationsRequestArgs,
}

impl SetLinearFixTicketTeamIntegrationsRequest {
    pub fn builder() -> SetLinearFixTicketTeamIntegrationsRequestBuilder {
        <SetLinearFixTicketTeamIntegrationsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetLinearFixTicketTeamIntegrationsRequestBuilder {
    args: Option<SetLinearFixTicketTeamIntegrationsRequestArgs>,
}

impl SetLinearFixTicketTeamIntegrationsRequestBuilder {
    pub fn args(mut self, value: SetLinearFixTicketTeamIntegrationsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetLinearFixTicketTeamIntegrationsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](SetLinearFixTicketTeamIntegrationsRequestBuilder::args)
    pub fn build(self) -> Result<SetLinearFixTicketTeamIntegrationsRequest, BuildError> {
        Ok(SetLinearFixTicketTeamIntegrationsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

