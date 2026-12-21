pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt {
    #[serde(default)]
    pub at: i64,
    #[serde(rename = "userId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    pub status: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptStatus,
    pub receipt: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceipt,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptBuilder {
    at: Option<i64>,
    user_id: Option<String>,
    status: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptStatus>,
    receipt: Option<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceipt>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptBuilder {
    pub fn at(mut self, value: i64) -> Self {
        self.at = Some(value);
        self
    }

    pub fn user_id(mut self, value: impl Into<String>) -> Self {
        self.user_id = Some(value.into());
        self
    }

    pub fn status(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn receipt(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptReceipt) -> Self {
        self.receipt = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt`].
    /// This method will fail if any of the following fields are not set:
    /// - [`at`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptBuilder::at)
    /// - [`status`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptBuilder::status)
    /// - [`receipt`](QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceiptBuilder::receipt)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemRequestContractResolutionReceipt {
            at: self.at.ok_or_else(|| BuildError::missing_field("at"))?,
            user_id: self.user_id,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            receipt: self.receipt.ok_or_else(|| BuildError::missing_field("receipt"))?,
        })
    }
}
