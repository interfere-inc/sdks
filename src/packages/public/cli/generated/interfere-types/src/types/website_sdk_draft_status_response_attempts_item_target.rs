pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemTarget {
    #[serde(rename = "connectionId")]
    #[serde(default)]
    pub connection_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folders: Option<Vec<String>>,
    #[serde(rename = "installationId")]
    #[serde(default)]
    pub installation_id: String,
    #[serde(default)]
    pub path: String,
    #[serde(rename = "repositoryFullName")]
    #[serde(default)]
    pub repository_full_name: String,
    #[serde(rename = "repositoryId")]
    #[serde(default)]
    pub repository_id: String,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemTarget {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder {
    connection_id: Option<String>,
    folders: Option<Vec<String>>,
    installation_id: Option<String>,
    path: Option<String>,
    repository_full_name: Option<String>,
    repository_id: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder {
    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    pub fn folders(mut self, value: Vec<String>) -> Self {
        self.folders = Some(value);
        self
    }

    pub fn installation_id(mut self, value: impl Into<String>) -> Self {
        self.installation_id = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn repository_full_name(mut self, value: impl Into<String>) -> Self {
        self.repository_full_name = Some(value.into());
        self
    }

    pub fn repository_id(mut self, value: impl Into<String>) -> Self {
        self.repository_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemTarget`].
    /// This method will fail if any of the following fields are not set:
    /// - [`connection_id`](WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder::connection_id)
    /// - [`installation_id`](WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder::installation_id)
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder::path)
    /// - [`repository_full_name`](WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder::repository_full_name)
    /// - [`repository_id`](WebsiteSdkDraftStatusResponseAttemptsItemTargetBuilder::repository_id)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemTarget, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemTarget {
            connection_id: self.connection_id.ok_or_else(|| BuildError::missing_field("connection_id"))?,
            folders: self.folders,
            installation_id: self.installation_id.ok_or_else(|| BuildError::missing_field("installation_id"))?,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            repository_full_name: self.repository_full_name.ok_or_else(|| BuildError::missing_field("repository_full_name"))?,
            repository_id: self.repository_id.ok_or_else(|| BuildError::missing_field("repository_id"))?,
        })
    }
}
