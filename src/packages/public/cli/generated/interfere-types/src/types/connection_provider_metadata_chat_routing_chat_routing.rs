pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConnectionProviderMetadataChatRoutingChatRouting {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problems: Option<ConnectionProviderMetadataChatRoutingChatRoutingProblems>,
}

impl ConnectionProviderMetadataChatRoutingChatRouting {
    pub fn builder() -> ConnectionProviderMetadataChatRoutingChatRoutingBuilder {
        <ConnectionProviderMetadataChatRoutingChatRoutingBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionProviderMetadataChatRoutingChatRoutingBuilder {
    problems: Option<ConnectionProviderMetadataChatRoutingChatRoutingProblems>,
}

impl ConnectionProviderMetadataChatRoutingChatRoutingBuilder {
    pub fn problems(mut self, value: ConnectionProviderMetadataChatRoutingChatRoutingProblems) -> Self {
        self.problems = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConnectionProviderMetadataChatRoutingChatRouting`].
    pub fn build(self) -> Result<ConnectionProviderMetadataChatRoutingChatRouting, BuildError> {
        Ok(ConnectionProviderMetadataChatRoutingChatRouting {
            problems: self.problems,
        })
    }
}
