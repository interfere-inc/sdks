pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri {
    pub kind: TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriKind,
    #[serde(default)]
    pub uri: String,
}

impl TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri {
    pub fn builder() -> TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriBuilder {
        <TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriBuilder {
    kind: Option<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriKind>,
    uri: Option<String>,
}

impl TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriBuilder {
    pub fn kind(mut self, value: TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn uri(mut self, value: impl Into<String>) -> Self {
        self.uri = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriBuilder::kind)
    /// - [`uri`](TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUriBuilder::uri)
    pub fn build(self) -> Result<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri, BuildError> {
        Ok(TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            uri: self.uri.ok_or_else(|| BuildError::missing_field("uri"))?,
        })
    }
}
