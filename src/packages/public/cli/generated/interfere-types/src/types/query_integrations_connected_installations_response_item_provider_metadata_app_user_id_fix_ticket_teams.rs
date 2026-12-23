pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams {
    #[serde(rename = "defaultTeam")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_team: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsDefaultTeam>,
    #[serde(default)]
    pub services: HashMap<String, QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder {
    default_team: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsDefaultTeam>,
    services: Option<HashMap<String, QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue>>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder {
    pub fn default_team(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsDefaultTeam) -> Self {
        self.default_team = Some(value);
        self
    }

    pub fn services(mut self, value: HashMap<String, QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue>) -> Self {
        self.services = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`services`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder::services)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams {
            default_team: self.default_team,
            services: self.services.ok_or_else(|| BuildError::missing_field("services"))?,
        })
    }
}
