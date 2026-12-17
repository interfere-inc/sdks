pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValue {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub framework: Option<String>,
    #[serde(rename = "repositoryId")]
    #[serde(default)]
    pub repository_id: String,
    #[serde(rename = "repositoryName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repository_name: Option<String>,
    #[serde(rename = "rootDirectory")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_directory: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValue {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValueBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValueBuilder {
    framework: Option<String>,
    repository_id: Option<String>,
    repository_name: Option<String>,
    root_directory: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValueBuilder {
    pub fn framework(mut self, value: impl Into<String>) -> Self {
        self.framework = Some(value.into());
        self
    }

    pub fn repository_id(mut self, value: impl Into<String>) -> Self {
        self.repository_id = Some(value.into());
        self
    }

    pub fn repository_name(mut self, value: impl Into<String>) -> Self {
        self.repository_name = Some(value.into());
        self
    }

    pub fn root_directory(mut self, value: impl Into<String>) -> Self {
        self.root_directory = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`repository_id`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValueBuilder::repository_id)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValue, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataEmailProjectRepositoriesValue {
            framework: self.framework,
            repository_id: self.repository_id.ok_or_else(|| BuildError::missing_field("repository_id"))?,
            repository_name: self.repository_name,
            root_directory: self.root_directory,
        })
    }
}
