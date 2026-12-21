pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason {
    #[serde(default)]
    pub attempts: i64,
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonKind,
    pub reason: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonReason,
    pub rejection: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonRejection,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonBuilder {
    attempts: Option<i64>,
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonKind>,
    reason: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonReason>,
    rejection: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonRejection>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonBuilder {
    pub fn attempts(mut self, value: i64) -> Self {
        self.attempts = Some(value);
        self
    }

    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn reason(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn rejection(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonRejection) -> Self {
        self.rejection = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempts`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonBuilder::attempts)
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonBuilder::kind)
    /// - [`reason`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonBuilder::reason)
    /// - [`rejection`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReasonBuilder::rejection)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapPublicationReason {
            attempts: self.attempts.ok_or_else(|| BuildError::missing_field("attempts"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            rejection: self.rejection.ok_or_else(|| BuildError::missing_field("rejection"))?,
        })
    }
}
