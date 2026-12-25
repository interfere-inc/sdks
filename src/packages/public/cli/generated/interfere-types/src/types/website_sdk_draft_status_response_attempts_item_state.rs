pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemState {
        WebsiteSdkDraftStatusResponseAttemptsItemStateZero(WebsiteSdkDraftStatusResponseAttemptsItemStateZero),

        WebsiteSdkDraftStatusResponseAttemptsItemStateOne(WebsiteSdkDraftStatusResponseAttemptsItemStateOne),

        WebsiteSdkDraftStatusResponseAttemptsItemStateTwo(WebsiteSdkDraftStatusResponseAttemptsItemStateTwo),

        WebsiteSdkDraftStatusResponseAttemptsItemStateThree(WebsiteSdkDraftStatusResponseAttemptsItemStateThree),

        WebsiteSdkDraftStatusResponseAttemptsItemStateFour(WebsiteSdkDraftStatusResponseAttemptsItemStateFour),

        WebsiteSdkDraftStatusResponseAttemptsItemStateFive(WebsiteSdkDraftStatusResponseAttemptsItemStateFive),

        WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished(WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished),

        WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence(WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence),

        WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift(WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift),

        WebsiteSdkDraftStatusResponseAttemptsItemStateNine(WebsiteSdkDraftStatusResponseAttemptsItemStateNine),

        WebsiteSdkDraftStatusResponseAttemptsItemStateTen(WebsiteSdkDraftStatusResponseAttemptsItemStateTen),

        WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation(WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation),

        WebsiteSdkDraftStatusResponseAttemptsItemStateStatus(WebsiteSdkDraftStatusResponseAttemptsItemStateStatus),
}

impl WebsiteSdkDraftStatusResponseAttemptsItemState {
    pub fn is_website_sdk_draft_status_response_attempts_item_state_zero(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateZero(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_one(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateOne(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_two(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateTwo(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_three(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateThree(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_four(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateFour(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_five(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateFive(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_unfinished(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_evidence(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_base_drift(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_nine(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateNine(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_ten(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateTen(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_explanation(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation(_))
    }

    pub fn is_website_sdk_draft_status_response_attempts_item_state_status(&self) -> bool {
        matches!(self, Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatus(_))
    }


    pub fn as_website_sdk_draft_status_response_attempts_item_state_zero(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateZero> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_zero(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateZero> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_one(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateOne> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_one(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateOne> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_two(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateTwo> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_two(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTwo> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_three(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateThree> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_three(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateThree> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_four(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateFour> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateFour(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_four(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateFour> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateFour(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_five(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateFive> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateFive(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_five(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateFive> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateFive(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_unfinished(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_unfinished(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_evidence(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_evidence(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_base_drift(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_base_drift(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_nine(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateNine> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateNine(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_nine(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateNine> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateNine(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_ten(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateTen> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateTen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_ten(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateTen> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateTen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_explanation(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_explanation(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_website_sdk_draft_status_response_attempts_item_state_status(&self) -> Option<&WebsiteSdkDraftStatusResponseAttemptsItemStateStatus> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatus(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_website_sdk_draft_status_response_attempts_item_state_status(self) -> Option<WebsiteSdkDraftStatusResponseAttemptsItemStateStatus> {
        match self {
                    Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatus(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateTwo(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateFour(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateFive(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinished(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateEvidence(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDrift(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateNine(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateTen(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateExplanation(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::WebsiteSdkDraftStatusResponseAttemptsItemStateStatus(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
