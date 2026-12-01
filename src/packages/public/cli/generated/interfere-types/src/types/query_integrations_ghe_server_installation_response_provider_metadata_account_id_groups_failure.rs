pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailure {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub request: String,
}

impl QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailure {
    pub fn builder() -> QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailureBuilder {
        <QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailureBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailureBuilder {
    status: Option<i64>,
    r#type: Option<String>,
    message: Option<String>,
    request: Option<String>,
}

impl QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailureBuilder {
    pub fn status(mut self, value: i64) -> Self {
        self.status = Some(value);
        self
    }

    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    pub fn request(mut self, value: impl Into<String>) -> Self {
        self.request = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailure`].
    /// This method will fail if any of the following fields are not set:
    /// - [`message`](QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailureBuilder::message)
    /// - [`request`](QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailureBuilder::request)
    pub fn build(self) -> Result<QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailure, BuildError> {
        Ok(QueryIntegrationsGheServerInstallationResponseProviderMetadataAccountIdGroupsFailure {
            status: self.status,
            r#type: self.r#type,
            message: self.message.ok_or_else(|| BuildError::missing_field("message"))?,
            request: self.request.ok_or_else(|| BuildError::missing_field("request"))?,
        })
    }
}
