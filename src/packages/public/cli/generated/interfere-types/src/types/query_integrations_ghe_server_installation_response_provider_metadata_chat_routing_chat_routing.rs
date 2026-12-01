pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
        <QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRoutingProblems>,
}

impl QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(QueryIntegrationsGheServerInstallationResponseProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
