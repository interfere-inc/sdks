pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRoutingBuilder {
        <QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(QueryIntegrationsByIdResponseProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
