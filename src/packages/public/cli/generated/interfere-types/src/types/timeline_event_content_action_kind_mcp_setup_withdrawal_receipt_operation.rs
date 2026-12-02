pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperation {
        TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero(TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero),

        TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne(TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne),

        TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationArguments(TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationArguments),

        TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri(TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri),
}

impl TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperation {
    pub fn is_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_zero(&self) -> bool {
        matches!(self, Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero(_))
    }

    pub fn is_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_one(&self) -> bool {
        matches!(self, Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne(_))
    }

    pub fn is_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_arguments(&self) -> bool {
        matches!(self, Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationArguments(_))
    }

    pub fn is_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_uri(&self) -> bool {
        matches!(self, Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri(_))
    }


    pub fn as_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_zero(&self) -> Option<&TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero> {
        match self {
                    Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_zero(self) -> Option<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero> {
        match self {
                    Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_one(&self) -> Option<&TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne> {
        match self {
                    Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_one(self) -> Option<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne> {
        match self {
                    Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_arguments(&self) -> Option<&TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationArguments> {
        match self {
                    Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationArguments(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_arguments(self) -> Option<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationArguments> {
        match self {
                    Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationArguments(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_uri(&self) -> Option<&TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri> {
        match self {
                    Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_timeline_event_content_action_kind_mcp_setup_withdrawal_receipt_operation_uri(self) -> Option<TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri> {
        match self {
                    Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationArguments(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::TimelineEventContentActionKindMcpSetupWithdrawalReceiptOperationUri(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
