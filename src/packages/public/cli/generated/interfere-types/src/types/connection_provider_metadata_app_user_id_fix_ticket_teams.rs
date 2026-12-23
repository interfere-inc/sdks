pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ConnectionProviderMetadataAppUserIdFixTicketTeams {
    #[serde(rename = "defaultTeam")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_team: Option<ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeam>,
    #[serde(default)]
    pub services: HashMap<String, ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValue>,
}

impl ConnectionProviderMetadataAppUserIdFixTicketTeams {
    pub fn builder() -> ConnectionProviderMetadataAppUserIdFixTicketTeamsBuilder {
        <ConnectionProviderMetadataAppUserIdFixTicketTeamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataAppUserIdFixTicketTeamsBuilder {
    default_team: Option<ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeam>,
    services: Option<HashMap<String, ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValue>>,
}

impl ConnectionProviderMetadataAppUserIdFixTicketTeamsBuilder {
    pub fn default_team(mut self, value: ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeam) -> Self {
        self.default_team = Some(value);
        self
    }

    pub fn services(mut self, value: HashMap<String, ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValue>) -> Self {
        self.services = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataAppUserIdFixTicketTeams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`services`](ConnectionProviderMetadataAppUserIdFixTicketTeamsBuilder::services)
    pub fn build(self) -> Result<ConnectionProviderMetadataAppUserIdFixTicketTeams, BuildError> {
        Ok(ConnectionProviderMetadataAppUserIdFixTicketTeams {
            default_team: self.default_team,
            services: self.services.ok_or_else(|| BuildError::missing_field("services"))?,
        })
    }
}
