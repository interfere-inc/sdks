pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId {
    #[serde(default)]
    pub version: String,
    #[serde(rename = "confirmationId")]
    #[serde(default)]
    pub confirmation_id: String,
    #[serde(rename = "problemId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem_id: Option<String>,
    #[serde(default)]
    pub statement: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdMetadata>,
    #[serde(rename = "factIds")]
    #[serde(default)]
    pub fact_ids: Vec<String>,
    #[serde(rename = "factDigests")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fact_digests: Option<HashMap<String, String>>,
    #[serde(rename = "observedWindow")]
    #[serde(default)]
    pub observed_window: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdObservedWindow,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder {
    version: Option<String>,
    confirmation_id: Option<String>,
    problem_id: Option<String>,
    statement: Option<String>,
    metadata: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdMetadata>,
    fact_ids: Option<Vec<String>>,
    fact_digests: Option<HashMap<String, String>>,
    observed_window: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdObservedWindow>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder {
    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn confirmation_id(mut self, value: impl Into<String>) -> Self {
        self.confirmation_id = Some(value.into());
        self
    }

    pub fn problem_id(mut self, value: impl Into<String>) -> Self {
        self.problem_id = Some(value.into());
        self
    }

    pub fn statement(mut self, value: impl Into<String>) -> Self {
        self.statement = Some(value.into());
        self
    }

    pub fn metadata(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdMetadata) -> Self {
        self.metadata = Some(value);
        self
    }

    pub fn fact_ids(mut self, value: Vec<String>) -> Self {
        self.fact_ids = Some(value);
        self
    }

    pub fn fact_digests(mut self, value: HashMap<String, String>) -> Self {
        self.fact_digests = Some(value);
        self
    }

    pub fn observed_window(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdObservedWindow) -> Self {
        self.observed_window = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`version`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder::version)
    /// - [`confirmation_id`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder::confirmation_id)
    /// - [`statement`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder::statement)
    /// - [`fact_ids`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder::fact_ids)
    /// - [`observed_window`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationIdBuilder::observed_window)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentElevenConfirmationId {
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
            confirmation_id: self.confirmation_id.ok_or_else(|| BuildError::missing_field("confirmation_id"))?,
            problem_id: self.problem_id,
            statement: self.statement.ok_or_else(|| BuildError::missing_field("statement"))?,
            metadata: self.metadata,
            fact_ids: self.fact_ids.ok_or_else(|| BuildError::missing_field("fact_ids"))?,
            fact_digests: self.fact_digests,
            observed_window: self.observed_window.ok_or_else(|| BuildError::missing_field("observed_window"))?,
        })
    }
}
