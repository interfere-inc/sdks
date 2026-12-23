pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeam {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

impl ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeam {
    pub fn builder() -> ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeamBuilder {
        <ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeamBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeamBuilder {
    id: Option<String>,
    name: Option<String>,
}

impl ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeamBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeam`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeamBuilder::id)
    /// - [`name`](ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeamBuilder::name)
    pub fn build(self) -> Result<ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeam, BuildError> {
        Ok(ConnectionProviderMetadataAppUserIdFixTicketTeamsDefaultTeam {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
        })
    }
}
