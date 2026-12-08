pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroups {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsFailure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsStatus>,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "syncedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<i64>,
}

impl QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroups {
    pub fn builder() -> QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsBuilder {
        <QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsBuilder {
    account: Option<String>,
    enabled: Option<bool>,
    failure: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsFailure>,
    status: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsStatus>,
    synced_at: Option<i64>,
}

impl QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsBuilder {
    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn failure(mut self, value: QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsFailure) -> Self {
        self.failure = Some(value);
        self
    }

    pub fn status(mut self, value: QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroupsStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn synced_at(mut self, value: i64) -> Self {
        self.synced_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroups`].
    pub fn build(self) -> Result<QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroups, BuildError> {
        Ok(QueryIntegrationsAttioInstallationResponseProviderMetadataTwoGroups {
            account: self.account,
            enabled: self.enabled,
            failure: self.failure,
            status: self.status,
            synced_at: self.synced_at,
        })
    }
}
