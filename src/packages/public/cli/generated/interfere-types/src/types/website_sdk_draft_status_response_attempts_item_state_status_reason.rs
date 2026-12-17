pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason {
        WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonZero(WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonZero),

        WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne(WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne),
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason {
    pub fn is_website_sdk_draft_status_response_attempts_item_state_status_reason_zero(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonZero(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_status_reason_one(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne(_))
    }


    pub fn as_website_sdk_draft_status_response_attempts_item_state_status_reason_zero(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonZero> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_status_reason_zero(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonZero> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_status_reason_one(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_status_reason_one(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatusReasonOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
