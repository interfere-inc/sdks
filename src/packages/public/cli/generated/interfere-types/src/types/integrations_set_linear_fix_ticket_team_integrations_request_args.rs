pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetLinearFixTicketTeamIntegrationsRequestArgs {
    #[serde(rename = "connectionId")]
    #[serde(default)]
    pub connection_id: String,
    #[serde(rename = "serviceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service_id: Option<String>,
    #[serde(rename = "previousServiceId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_service_id: Option<String>,
    #[serde(rename = "teamId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_id: Option<String>,
    #[serde(rename = "teamName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub team_name: Option<String>,
}

impl SetLinearFixTicketTeamIntegrationsRequestArgs {
    pub fn builder() -> SetLinearFixTicketTeamIntegrationsRequestArgsBuilder {
        <SetLinearFixTicketTeamIntegrationsRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetLinearFixTicketTeamIntegrationsRequestArgsBuilder {
    connection_id: Option<String>,
    service_id: Option<String>,
    previous_service_id: Option<String>,
    team_id: Option<String>,
    team_name: Option<String>,
}

impl SetLinearFixTicketTeamIntegrationsRequestArgsBuilder {
    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    pub fn service_id(mut self, value: impl Into<String>) -> Self {
        self.service_id = Some(value.into());
        self
    }

    pub fn previous_service_id(mut self, value: impl Into<String>) -> Self {
        self.previous_service_id = Some(value.into());
        self
    }

    pub fn team_id(mut self, value: impl Into<String>) -> Self {
        self.team_id = Some(value.into());
        self
    }

    pub fn team_name(mut self, value: impl Into<String>) -> Self {
        self.team_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`SetLinearFixTicketTeamIntegrationsRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`connection_id`](SetLinearFixTicketTeamIntegrationsRequestArgsBuilder::connection_id)
    pub fn build(self) -> Result<SetLinearFixTicketTeamIntegrationsRequestArgs, BuildError> {
        Ok(SetLinearFixTicketTeamIntegrationsRequestArgs {
            connection_id: self.connection_id.ok_or_else(|| BuildError::missing_field("connection_id"))?,
            service_id: self.service_id,
            previous_service_id: self.previous_service_id,
            team_id: self.team_id,
            team_name: self.team_name,
        })
    }
}
