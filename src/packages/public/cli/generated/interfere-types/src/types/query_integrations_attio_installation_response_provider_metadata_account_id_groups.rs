pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroups {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsFailure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsStatus>,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "syncedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<i64>,
}

impl QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroups {
    pub fn builder() -> QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsBuilder {
        <QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsBuilder {
    account: Option<String>,
    enabled: Option<bool>,
    failure: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsFailure>,
    status: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsStatus>,
    synced_at: Option<i64>,
}

impl QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsBuilder {
    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn failure(mut self, value: QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsFailure) -> Self {
        self.failure = Some(value);
        self
    }

    pub fn status(mut self, value: QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroupsStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn synced_at(mut self, value: i64) -> Self {
        self.synced_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroups`].
    pub fn build(self) -> Result<QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroups, BuildError> {
        Ok(QueryIntegrationsAttioInstallationResponseProviderMetadataAccountIdGroups {
            account: self.account,
            enabled: self.enabled,
            failure: self.failure,
            status: self.status,
            synced_at: self.synced_at,
        })
    }
}
