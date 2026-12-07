pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailure {
    #[serde(default)]
    pub count: i64,
    #[serde(rename = "firstFailedAt")]
    #[serde(default)]
    pub first_failed_at: i64,
    #[serde(rename = "lastFailedAt")]
    #[serde(default)]
    pub last_failed_at: i64,
    #[serde(rename = "errorClass")]
    #[serde(default)]
    pub error_class: String,
    #[serde(rename = "causeClass")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause_class: Option<String>,
    #[serde(rename = "errorCode")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(rename = "tokenEndpointStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_endpoint_status: Option<i64>,
    #[serde(rename = "oauthError")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth_error: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailure {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailureBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailureBuilder {
    count: Option<i64>,
    first_failed_at: Option<i64>,
    last_failed_at: Option<i64>,
    error_class: Option<String>,
    cause_class: Option<String>,
    error_code: Option<String>,
    token_endpoint_status: Option<i64>,
    oauth_error: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailureBuilder {
    pub fn count(mut self, value: i64) -> Self {
        self.count = Some(value);
        self
    }

    pub fn first_failed_at(mut self, value: i64) -> Self {
        self.first_failed_at = Some(value);
        self
    }

    pub fn last_failed_at(mut self, value: i64) -> Self {
        self.last_failed_at = Some(value);
        self
    }

    pub fn error_class(mut self, value: impl Into<String>) -> Self {
        self.error_class = Some(value.into());
        self
    }

    pub fn cause_class(mut self, value: impl Into<String>) -> Self {
        self.cause_class = Some(value.into());
        self
    }

    pub fn error_code(mut self, value: impl Into<String>) -> Self {
        self.error_code = Some(value.into());
        self
    }

    pub fn token_endpoint_status(mut self, value: i64) -> Self {
        self.token_endpoint_status = Some(value);
        self
    }

    pub fn oauth_error(mut self, value: impl Into<String>) -> Self {
        self.oauth_error = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailure`].
    /// This method will fail if any of the following fields are not set:
    /// - [`count`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailureBuilder::count)
    /// - [`first_failed_at`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailureBuilder::first_failed_at)
    /// - [`last_failed_at`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailureBuilder::last_failed_at)
    /// - [`error_class`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailureBuilder::error_class)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailure, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataAuthenticationRefreshFailure {
            count: self.count.ok_or_else(|| BuildError::missing_field("count"))?,
            first_failed_at: self.first_failed_at.ok_or_else(|| BuildError::missing_field("first_failed_at"))?,
            last_failed_at: self.last_failed_at.ok_or_else(|| BuildError::missing_field("last_failed_at"))?,
            error_class: self.error_class.ok_or_else(|| BuildError::missing_field("error_class"))?,
            cause_class: self.cause_class,
            error_code: self.error_code,
            token_endpoint_status: self.token_endpoint_status,
            oauth_error: self.oauth_error,
        })
    }
}
