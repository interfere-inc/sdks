pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationNameKind,
    #[serde(rename = "integrationName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub integration_name: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationNameBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationNameBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationNameBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationNameKind>,
    integration_name: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationNameBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationNameKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn integration_name(mut self, value: impl Into<String>) -> Self {
        self.integration_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationNameBuilder::kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletionIntegrationName {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            integration_name: self.integration_name,
        })
    }
}
