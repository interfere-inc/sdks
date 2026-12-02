pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne {
    pub kind: TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOneKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
}

impl TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne {
    pub fn builder() -> TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder {
        <TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder {
    kind: Option<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOneKind>,
    cursor: Option<String>,
}

impl TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder {
    pub fn kind(mut self, value: TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOneKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOneBuilder::kind)
    pub fn build(self) -> Result<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne, BuildError> {
        Ok(TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            cursor: self.cursor,
        })
    }
}
