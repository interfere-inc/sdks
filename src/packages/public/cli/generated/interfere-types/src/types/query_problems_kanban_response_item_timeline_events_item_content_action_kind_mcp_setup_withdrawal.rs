pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawal {
    pub receipt: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceipt,
    #[serde(default)]
    pub at: i64,
    #[serde(default)]
    pub reason: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawal {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalBuilder {
    receipt: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceipt>,
    at: Option<i64>,
    reason: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalBuilder {
    pub fn receipt(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceipt) -> Self {
        self.receipt = Some(value);
        self
    }

    pub fn at(mut self, value: i64) -> Self {
        self.at = Some(value);
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawal`].
    /// This method will fail if any of the following fields are not set:
    /// - [`receipt`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalBuilder::receipt)
    /// - [`at`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalBuilder::at)
    /// - [`reason`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalBuilder::reason)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawal, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawal {
            receipt: self.receipt.ok_or_else(|| BuildError::missing_field("receipt"))?,
            at: self.at.ok_or_else(|| BuildError::missing_field("at"))?,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
        })
    }
}
