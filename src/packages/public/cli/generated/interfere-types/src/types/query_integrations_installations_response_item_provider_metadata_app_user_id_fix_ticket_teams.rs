pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams {
    #[serde(rename = "defaultTeam")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_team: Option<QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsDefaultTeam>,
    #[serde(default)]
    pub services: HashMap<String, QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams {
    pub fn builder() -> QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder {
        <QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder {
    default_team: Option<QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsDefaultTeam>,
    services: Option<HashMap<String, QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue>>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder {
    pub fn default_team(mut self, value: QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsDefaultTeam) -> Self {
        self.default_team = Some(value);
        self
    }

    pub fn services(mut self, value: HashMap<String, QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue>) -> Self {
        self.services = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams`].
    /// This method will fail if any of the following fields are not set:
    /// - [`services`](QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsBuilder::services)
    pub fn build(self) -> Result<QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams, BuildError> {
        Ok(QueryIntegrationsInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeams {
            default_team: self.default_team,
            services: self.services.ok_or_else(|| BuildError::missing_field("services"))?,
        })
    }
}
