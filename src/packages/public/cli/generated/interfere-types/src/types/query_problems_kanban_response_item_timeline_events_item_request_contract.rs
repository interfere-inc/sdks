pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContract {
    #[serde(default)]
    pub version: String,
    #[serde(rename = "askedBy")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asked_by: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractAskedBy>,
    #[serde(rename = "requiredEvidence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub required_evidence: Option<RequiredEvidence>,
    #[serde(default)]
    pub scope: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractScope,
    pub completion: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletion,
    pub resolution: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolution,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContract {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractBuilder {
    version: Option<String>,
    asked_by: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractAskedBy>,
    required_evidence: Option<RequiredEvidence>,
    scope: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractScope>,
    completion: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletion>,
    resolution: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolution>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractBuilder {
    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn asked_by(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractAskedBy) -> Self {
        self.asked_by = Some(value);
        self
    }

    pub fn required_evidence(mut self, value: RequiredEvidence) -> Self {
        self.required_evidence = Some(value);
        self
    }

    pub fn scope(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractScope) -> Self {
        self.scope = Some(value);
        self
    }

    pub fn completion(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractCompletion) -> Self {
        self.completion = Some(value);
        self
    }

    pub fn resolution(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolution) -> Self {
        self.resolution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContract`].
    /// This method will fail if any of the following fields are not set:
    /// - [`version`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractBuilder::version)
    /// - [`scope`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractBuilder::scope)
    /// - [`completion`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractBuilder::completion)
    /// - [`resolution`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractBuilder::resolution)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContract, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContract {
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
            asked_by: self.asked_by,
            required_evidence: self.required_evidence,
            scope: self.scope.ok_or_else(|| BuildError::missing_field("scope"))?,
            completion: self.completion.ok_or_else(|| BuildError::missing_field("completion"))?,
            resolution: self.resolution.ok_or_else(|| BuildError::missing_field("resolution"))?,
        })
    }
}
