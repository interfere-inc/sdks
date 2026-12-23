pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationIntegrationsSetLinearFixTicketTeamResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationIntegrationsSetLinearFixTicketTeamResponse {
    pub fn builder() -> MutationIntegrationsSetLinearFixTicketTeamResponseBuilder {
        <MutationIntegrationsSetLinearFixTicketTeamResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationIntegrationsSetLinearFixTicketTeamResponseBuilder {
    success: Option<bool>,
}

impl MutationIntegrationsSetLinearFixTicketTeamResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationIntegrationsSetLinearFixTicketTeamResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationIntegrationsSetLinearFixTicketTeamResponseBuilder::success)
    pub fn build(self) -> Result<MutationIntegrationsSetLinearFixTicketTeamResponse, BuildError> {
        Ok(MutationIntegrationsSetLinearFixTicketTeamResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
