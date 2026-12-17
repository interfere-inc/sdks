pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValue {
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

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValue {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValueBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValueBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValueBuilder {
    framework: Option<String>,
    repository_id: Option<String>,
    repository_name: Option<String>,
    root_directory: Option<String>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValueBuilder {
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

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValue`].
    /// This method will fail if any of the following fields are not set:
    /// - [`repository_id`](QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValueBuilder::repository_id)
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValue, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataSlugProjectRepositoriesValue {
            framework: self.framework,
            repository_id: self.repository_id.ok_or_else(|| BuildError::missing_field("repository_id"))?,
            repository_name: self.repository_name,
            root_directory: self.root_directory,
        })
    }
}
