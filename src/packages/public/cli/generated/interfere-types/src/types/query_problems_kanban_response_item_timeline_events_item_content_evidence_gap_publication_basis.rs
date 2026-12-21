pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis {
    #[serde(default)]
    pub attempts: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBasis>,
    pub decision: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisDecision,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback: Option<String>,
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisKind,
    pub rejection: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisRejection,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBuilder {
    attempts: Option<i64>,
    basis: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBasis>,
    decision: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisDecision>,
    feedback: Option<String>,
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisKind>,
    rejection: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisRejection>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBuilder {
    pub fn attempts(mut self, value: i64) -> Self {
        self.attempts = Some(value);
        self
    }

    pub fn basis(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBasis) -> Self {
        self.basis = Some(value);
        self
    }

    pub fn decision(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisDecision) -> Self {
        self.decision = Some(value);
        self
    }

    pub fn feedback(mut self, value: impl Into<String>) -> Self {
        self.feedback = Some(value.into());
        self
    }

    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn rejection(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisRejection) -> Self {
        self.rejection = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempts`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBuilder::attempts)
    /// - [`decision`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBuilder::decision)
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBuilder::kind)
    /// - [`rejection`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasisBuilder::rejection)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationBasis {
            attempts: self.attempts.ok_or_else(|| BuildError::missing_field("attempts"))?,
            basis: self.basis,
            decision: self.decision.ok_or_else(|| BuildError::missing_field("decision"))?,
            feedback: self.feedback,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            rejection: self.rejection.ok_or_else(|| BuildError::missing_field("rejection"))?,
        })
    }
}
