pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
        <QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(QueryIntegrationsAttioInstallationResponseProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
