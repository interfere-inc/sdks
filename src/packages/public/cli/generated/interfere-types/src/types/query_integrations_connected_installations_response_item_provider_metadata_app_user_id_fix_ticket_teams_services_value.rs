pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder::id)
    /// - [`name`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder::name)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketTeamsServicesValue {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
