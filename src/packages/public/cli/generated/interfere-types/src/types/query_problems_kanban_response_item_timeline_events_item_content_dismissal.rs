pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dismissal: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissal>,
    #[serde(rename = "recoveryEvidence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_evidence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRecoveryEvidence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recurrence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRecurrence>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalStatus>,
    #[serde(rename = "previousStatus")]
    pub previous_status: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalPreviousStatus,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalBuilder {
    dismissal: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissal>,
    recovery_evidence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRecoveryEvidence>,
    recurrence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRecurrence>,
    retry: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetry>,
    status: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalStatus>,
    previous_status: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalPreviousStatus>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalBuilder {
    pub fn dismissal(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissal) -> Self {
        self.dismissal = Some(value);
        self
    }

    pub fn recovery_evidence(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRecoveryEvidence) -> Self {
        self.recovery_evidence = Some(value);
        self
    }

    pub fn recurrence(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRecurrence) -> Self {
        self.recurrence = Some(value);
        self
    }

    pub fn retry(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalRetry) -> Self {
        self.retry = Some(value);
        self
    }

    pub fn status(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn previous_status(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalPreviousStatus) -> Self {
        self.previous_status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal`].
    /// This method will fail if any of the following fields are not set:
    /// - [`previous_status`](QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalBuilder::previous_status)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal {
            dismissal: self.dismissal,
            recovery_evidence: self.recovery_evidence,
            recurrence: self.recurrence,
            retry: self.retry,
            status: self.status,
            previous_status: self.previous_status.ok_or_else(|| BuildError::missing_field("previous_status"))?,
        })
    }
}
