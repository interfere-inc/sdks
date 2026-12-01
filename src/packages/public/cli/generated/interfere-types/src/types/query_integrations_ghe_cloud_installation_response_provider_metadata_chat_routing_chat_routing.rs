pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
        <QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
