pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTickets {
    #[serde(rename = "approvedAt")]
    #[serde(default)]
    pub approved_at: i64,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTickets {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketsBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketsBuilder {
    approved_at: Option<i64>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketsBuilder {
    pub fn approved_at(mut self, value: i64) -> Self {
        self.approved_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTickets`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approved_at`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTicketsBuilder::approved_at)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTickets, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAppUserIdFixTickets {
            approved_at: self.approved_at.ok_or_else(|| BuildError::missing_field("approved_at"))?,
        })
    }
}
