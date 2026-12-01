pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRoutingBuilder {
        <QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(QueryIntegrationsConnectedInstallationsResponseItemProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
