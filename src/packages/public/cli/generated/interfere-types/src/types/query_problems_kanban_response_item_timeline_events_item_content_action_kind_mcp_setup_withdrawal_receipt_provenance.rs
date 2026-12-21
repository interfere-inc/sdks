pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenance {
    #[serde(rename = "connectionId")]
    #[serde(default)]
    pub connection_id: String,
    #[serde(rename = "observedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub observed_at: DateTime<FixedOffset>,
    #[serde(rename = "retrievedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::flexible_datetime::offset")]
    pub retrieved_at: DateTime<FixedOffset>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenance {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenanceBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenanceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenanceBuilder {
    connection_id: Option<String>,
    observed_at: Option<DateTime<FixedOffset>>,
    retrieved_at: Option<DateTime<FixedOffset>>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenanceBuilder {
    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    pub fn observed_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.observed_at = Some(value);
        self
    }

    pub fn retrieved_at(mut self, value: DateTime<FixedOffset>) -> Self {
        self.retrieved_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenance`].
    /// This method will fail if any of the following fields are not set:
    /// - [`connection_id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenanceBuilder::connection_id)
    /// - [`observed_at`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenanceBuilder::observed_at)
    /// - [`retrieved_at`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenanceBuilder::retrieved_at)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenance, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptProvenance {
            connection_id: self.connection_id.ok_or_else(|| BuildError::missing_field("connection_id"))?,
            observed_at: self.observed_at.ok_or_else(|| BuildError::missing_field("observed_at"))?,
            retrieved_at: self.retrieved_at.ok_or_else(|| BuildError::missing_field("retrieved_at"))?,
        })
    }
}
