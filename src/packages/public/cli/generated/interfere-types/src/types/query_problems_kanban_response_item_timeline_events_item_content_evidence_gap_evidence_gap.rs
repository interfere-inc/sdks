pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGap {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostic: Option<String>,
    #[serde(rename = "missingEvidence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_evidence: Option<String>,
    #[serde(rename = "replayDisabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay_disabled: Option<bool>,
    #[serde(rename = "sharedAsk")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shared_ask: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAsk>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapService>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurface>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGap {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapKind>,
    diagnostic: Option<String>,
    missing_evidence: Option<String>,
    replay_disabled: Option<bool>,
    shared_ask: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAsk>,
    service: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapService>,
    surface: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurface>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn diagnostic(mut self, value: impl Into<String>) -> Self {
        self.diagnostic = Some(value.into());
        self
    }

    pub fn missing_evidence(mut self, value: impl Into<String>) -> Self {
        self.missing_evidence = Some(value.into());
        self
    }

    pub fn replay_disabled(mut self, value: bool) -> Self {
        self.replay_disabled = Some(value);
        self
    }

    pub fn shared_ask(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAsk) -> Self {
        self.shared_ask = Some(value);
        self
    }

    pub fn service(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapService) -> Self {
        self.service = Some(value);
        self
    }

    pub fn surface(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurface) -> Self {
        self.surface = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapBuilder::kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGap, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGap {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            diagnostic: self.diagnostic,
            missing_evidence: self.missing_evidence,
            replay_disabled: self.replay_disabled,
            shared_ask: self.shared_ask,
            service: self.service,
            surface: self.surface,
        })
    }
}
