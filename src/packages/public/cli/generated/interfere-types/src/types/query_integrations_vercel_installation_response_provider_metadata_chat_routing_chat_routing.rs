pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
        <QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(QueryIntegrationsVercelInstallationResponseProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
