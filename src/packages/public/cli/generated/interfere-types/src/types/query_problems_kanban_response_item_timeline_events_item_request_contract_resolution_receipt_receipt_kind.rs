pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindKind,
    #[serde(rename = "observedAt")]
    #[serde(default)]
    pub observed_at: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub evidence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindEvidence>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindKind>,
    observed_at: Option<i64>,
    evidence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindEvidence>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn observed_at(mut self, value: i64) -> Self {
        self.observed_at = Some(value);
        self
    }

    pub fn evidence(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindEvidence) -> Self {
        self.evidence = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindBuilder::kind)
    /// - [`observed_at`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKindBuilder::observed_at)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceiptKind {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            observed_at: self.observed_at.ok_or_else(|| BuildError::missing_field("observed_at"))?,
            evidence: self.evidence,
        })
    }
}
