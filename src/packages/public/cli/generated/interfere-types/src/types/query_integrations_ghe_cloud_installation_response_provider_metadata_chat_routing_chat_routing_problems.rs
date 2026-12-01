pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblems {
    #[serde(rename = "channelId")]
    #[serde(default)]
    pub channel_id: String,
    #[serde(rename = "channelName")]
    #[serde(default)]
    pub channel_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threshold: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsThreshold>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblems {
    pub fn builder() -> QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsBuilder {
        <QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsBuilder {
    channel_id: Option<String>,
    channel_name: Option<String>,
    threshold: Option<QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsThreshold>,
}

impl QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsBuilder {
    pub fn channel_id(mut self, value: impl Into<String>) -> Self {
        self.channel_id = Some(value.into());
        self
    }

    pub fn channel_name(mut self, value: impl Into<String>) -> Self {
        self.channel_name = Some(value.into());
        self
    }

    pub fn threshold(mut self, value: QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsThreshold) -> Self {
        self.threshold = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblems`].
    /// This method will fail if any of the following fields are not set:
    /// - [`channel_id`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsBuilder::channel_id)
    /// - [`channel_name`](QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblemsBuilder::channel_name)
    pub fn build(self) -> Result<QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblems, BuildError> {
        Ok(QueryIntegrationsGheCloudInstallationResponseProviderMetadataChatRoutingChatRoutingProblems {
            channel_id: self.channel_id.ok_or_else(|| BuildError::missing_field("channel_id"))?,
            channel_name: self.channel_name.ok_or_else(|| BuildError::missing_field("channel_name"))?,
            threshold: self.threshold,
        })
    }
}
