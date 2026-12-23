pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValue {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValue {
    pub fn builder() -> ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder {
        <ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder::id)
    /// - [`name`](ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValueBuilder::name)
    pub fn build(self) -> Result<ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValue, BuildError> {
        Ok(ConnectionProviderMetadataAppUserIdFixTicketTeamsServicesValue {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
