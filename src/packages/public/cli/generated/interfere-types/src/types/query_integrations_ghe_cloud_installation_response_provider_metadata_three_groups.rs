pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroups {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsFailure>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsStatus>,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "syncedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synced_at: Option<i64>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroups {
    pub fn builder() -> QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsBuilder {
        <QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsBuilder {
    account: Option<String>,
    enabled: Option<bool>,
    failure: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsFailure>,
    status: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsStatus>,
    synced_at: Option<i64>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsBuilder {
    pub fn account(mut self, value: impl Into<String>) -> Self {
        self.account = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn failure(mut self, value: QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsFailure) -> Self {
        self.failure = Some(value);
        self
    }

    pub fn status(mut self, value: QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroupsStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn synced_at(mut self, value: i64) -> Self {
        self.synced_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroups`].
    pub fn build(self) -> Result<QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroups, BuildError> {
        Ok(QueryIntegrationsGheCloudInstallationResponseProviderMetadataThreeGroups {
            account: self.account,
            enabled: self.enabled,
            failure: self.failure,
            status: self.status,
            synced_at: self.synced_at,
        })
    }
}
