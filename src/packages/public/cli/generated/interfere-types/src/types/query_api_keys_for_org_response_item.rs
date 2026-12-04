pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryApiKeysForOrgResponseItem {
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub created_at: f64,
    #[serde(rename = "deletedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub deleted_at: Option<f64>,
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub updated_at: f64,
    #[serde(rename = "clerkApiKeyId")]
    #[serde(default)]
    pub clerk_api_key_id: String,
    #[serde(rename = "createdByUserId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_by_user_id: Option<String>,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "keyHint")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_hint: Option<String>,
    #[serde(rename = "lastUsedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub last_used_at: Option<f64>,
    #[serde(rename = "managedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub managed_at: Option<f64>,
    #[serde(rename = "managedByConnectionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by_connection_id: Option<String>,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "organizationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub organization_id: Option<String>,
}

impl QueryApiKeysForOrgResponseItem {
    pub fn builder() -> QueryApiKeysForOrgResponseItemBuilder {
        <QueryApiKeysForOrgResponseItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryApiKeysForOrgResponseItemBuilder {
    created_at: Option<f64>,
    deleted_at: Option<f64>,
    updated_at: Option<f64>,
    clerk_api_key_id: Option<String>,
    created_by_user_id: Option<String>,
    id: Option<String>,
    key_hint: Option<String>,
    last_used_at: Option<f64>,
    managed_at: Option<f64>,
    managed_by_connection_id: Option<String>,
    name: Option<String>,
    organization_id: Option<String>,
}

impl QueryApiKeysForOrgResponseItemBuilder {
    pub fn created_at(mut self, value: f64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn deleted_at(mut self, value: f64) -> Self {
        self.deleted_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: f64) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn clerk_api_key_id(mut self, value: impl Into<String>) -> Self {
        self.clerk_api_key_id = Some(value.into());
        self
    }

    pub fn created_by_user_id(mut self, value: impl Into<String>) -> Self {
        self.created_by_user_id = Some(value.into());
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn key_hint(mut self, value: impl Into<String>) -> Self {
        self.key_hint = Some(value.into());
        self
    }

    pub fn last_used_at(mut self, value: f64) -> Self {
        self.last_used_at = Some(value);
        self
    }

    pub fn managed_at(mut self, value: f64) -> Self {
        self.managed_at = Some(value);
        self
    }

    pub fn managed_by_connection_id(mut self, value: impl Into<String>) -> Self {
        self.managed_by_connection_id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryApiKeysForOrgResponseItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](QueryApiKeysForOrgResponseItemBuilder::created_at)
    /// - [`updated_at`](QueryApiKeysForOrgResponseItemBuilder::updated_at)
    /// - [`clerk_api_key_id`](QueryApiKeysForOrgResponseItemBuilder::clerk_api_key_id)
    /// - [`id`](QueryApiKeysForOrgResponseItemBuilder::id)
    /// - [`name`](QueryApiKeysForOrgResponseItemBuilder::name)
    pub fn build(self) -> Result<QueryApiKeysForOrgResponseItem, BuildError> {
        Ok(QueryApiKeysForOrgResponseItem {
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            deleted_at: self.deleted_at,
            updated_at: self.updated_at.ok_or_else(|| BuildError::missing_field("updated_at"))?,
            clerk_api_key_id: self.clerk_api_key_id.ok_or_else(|| BuildError::missing_field("clerk_api_key_id"))?,
            created_by_user_id: self.created_by_user_id,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            key_hint: self.key_hint,
            last_used_at: self.last_used_at,
            managed_at: self.managed_at,
            managed_by_connection_id: self.managed_by_connection_id,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            organization_id: self.organization_id,
        })
    }
}
