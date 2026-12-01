pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
        <QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(QueryIntegrationsSlackInstallationResponseProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
