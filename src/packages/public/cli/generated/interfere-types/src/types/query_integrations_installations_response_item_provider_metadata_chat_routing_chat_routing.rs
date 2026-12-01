pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRoutingBuilder {
        <QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(QueryIntegrationsInstallationsResponseItemProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
