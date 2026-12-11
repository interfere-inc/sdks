pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryTenantsExternalLinksResponseItem {
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub created_at: f64,
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub updated_at: f64,
    pub provider: QueryTenantsExternalLinksResponseItemProvider,
    #[serde(default)]
    pub url: String,
    #[serde(rename = "organizationId")]
    #[serde(default)]
    pub organization_id: String,
    #[serde(rename = "tenantId")]
    #[serde(default)]
    pub tenant_id: String,
    #[serde(rename = "connectionId")]
    #[serde(default)]
    pub connection_id: String,
}

impl QueryTenantsExternalLinksResponseItem {
    pub fn builder() -> QueryTenantsExternalLinksResponseItemBuilder {
        <QueryTenantsExternalLinksResponseItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryTenantsExternalLinksResponseItemBuilder {
    created_at: Option<f64>,
    updated_at: Option<f64>,
    provider: Option<QueryTenantsExternalLinksResponseItemProvider>,
    url: Option<String>,
    organization_id: Option<String>,
    tenant_id: Option<String>,
    connection_id: Option<String>,
}

impl QueryTenantsExternalLinksResponseItemBuilder {
    pub fn created_at(mut self, value: f64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: f64) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn provider(mut self, value: QueryTenantsExternalLinksResponseItemProvider) -> Self {
        self.provider = Some(value);
        self
    }

    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    pub fn organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_id = Some(value.into());
        self
    }

    pub fn tenant_id(mut self, value: impl Into<String>) -> Self {
        self.tenant_id = Some(value.into());
        self
    }

    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryTenantsExternalLinksResponseItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](QueryTenantsExternalLinksResponseItemBuilder::created_at)
    /// - [`updated_at`](QueryTenantsExternalLinksResponseItemBuilder::updated_at)
    /// - [`provider`](QueryTenantsExternalLinksResponseItemBuilder::provider)
    /// - [`url`](QueryTenantsExternalLinksResponseItemBuilder::url)
    /// - [`organization_id`](QueryTenantsExternalLinksResponseItemBuilder::organization_id)
    /// - [`tenant_id`](QueryTenantsExternalLinksResponseItemBuilder::tenant_id)
    /// - [`connection_id`](QueryTenantsExternalLinksResponseItemBuilder::connection_id)
    pub fn build(self) -> Result<QueryTenantsExternalLinksResponseItem, BuildError> {
        Ok(QueryTenantsExternalLinksResponseItem {
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            updated_at: self.updated_at.ok_or_else(|| BuildError::missing_field("updated_at"))?,
            provider: self.provider.ok_or_else(|| BuildError::missing_field("provider"))?,
            url: self.url.ok_or_else(|| BuildError::missing_field("url"))?,
            organization_id: self.organization_id.ok_or_else(|| BuildError::missing_field("organization_id"))?,
            tenant_id: self.tenant_id.ok_or_else(|| BuildError::missing_field("tenant_id"))?,
            connection_id: self.connection_id.ok_or_else(|| BuildError::missing_field("connection_id"))?,
        })
    }
}
