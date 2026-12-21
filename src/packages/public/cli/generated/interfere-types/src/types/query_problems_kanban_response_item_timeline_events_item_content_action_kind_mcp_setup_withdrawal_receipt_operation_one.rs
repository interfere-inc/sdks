pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOne {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOneKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOne {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOneKind>,
    cursor: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOneKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder::kind)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOne, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationOne {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            cursor: self.cursor,
        })
    }
}
