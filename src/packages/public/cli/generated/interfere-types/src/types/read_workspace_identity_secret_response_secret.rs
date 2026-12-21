pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReadWorkspaceIdentitySecretResponseSecret {
    /// When the secret was first created, in Unix milliseconds.
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: i64,
    /// When the secret was last rolled, in Unix milliseconds.
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    pub updated_at: i64,
    /// When the previous secret stops verifying signatures, in Unix milliseconds. Null when no rotation is in its grace period.
    #[serde(rename = "previousExpiresAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_expires_at: Option<i64>,
    /// Integration connection that created the secret and keeps it in the deployment environment. Null for a secret created by hand.
    #[serde(rename = "managedByConnectionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub managed_by_connection_id: Option<String>,
}

impl ReadWorkspaceIdentitySecretResponseSecret {
    pub fn builder() -> ReadWorkspaceIdentitySecretResponseSecretBuilder {
        <ReadWorkspaceIdentitySecretResponseSecretBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReadWorkspaceIdentitySecretResponseSecretBuilder {
    created_at: Option<i64>,
    updated_at: Option<i64>,
    previous_expires_at: Option<i64>,
    managed_by_connection_id: Option<String>,
}

impl ReadWorkspaceIdentitySecretResponseSecretBuilder {
    pub fn created_at(mut self, value: i64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: i64) -> Self {
        self.updated_at = Some(value);
        self
    }

    pub fn previous_expires_at(mut self, value: i64) -> Self {
        self.previous_expires_at = Some(value);
        self
    }

    pub fn managed_by_connection_id(mut self, value: impl Into<String>) -> Self {
        self.managed_by_connection_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ReadWorkspaceIdentitySecretResponseSecret`].
    /// This method will fail if any of the following fields are not set:
    /// - [`created_at`](ReadWorkspaceIdentitySecretResponseSecretBuilder::created_at)
    /// - [`updated_at`](ReadWorkspaceIdentitySecretResponseSecretBuilder::updated_at)
    pub fn build(self) -> Result<ReadWorkspaceIdentitySecretResponseSecret, BuildError> {
        Ok(ReadWorkspaceIdentitySecretResponseSecret {
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            updated_at: self.updated_at.ok_or_else(|| BuildError::missing_field("updated_at"))?,
            previous_expires_at: self.previous_expires_at,
            managed_by_connection_id: self.managed_by_connection_id,
        })
    }
}
