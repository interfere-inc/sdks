pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionKind,
    #[serde(default)]
    pub connection: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionConnection,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionEvidence>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionKind>,
    connection: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionConnection>,
    evidence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionEvidence>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn connection(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionConnection) -> Self {
        self.connection = Some(value);
        self
    }

    pub fn evidence(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionEvidence) -> Self {
        self.evidence = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionBuilder::kind)
    /// - [`connection`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnectionBuilder::connection)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptConnection {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            connection: self.connection.ok_or_else(|| BuildError::missing_field("connection"))?,
            evidence: self.evidence,
        })
    }
}
