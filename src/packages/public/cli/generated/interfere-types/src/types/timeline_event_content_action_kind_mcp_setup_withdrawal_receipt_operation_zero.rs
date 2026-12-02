pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero {
    pub kind: TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZeroKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cursor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero {
    pub fn builder() -> TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZeroBuilder {
        <TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZeroBuilder {
    kind: Option<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZeroKind>,
    cursor: Option<String>,
    name: Option<String>,
}

impl TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZeroBuilder {
    pub fn kind(mut self, value: TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZeroKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        self.cursor = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZeroBuilder::kind)
    pub fn build(self) -> Result<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero, BuildError> {
        Ok(TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            cursor: self.cursor,
            name: self.name,
        })
    }
}
