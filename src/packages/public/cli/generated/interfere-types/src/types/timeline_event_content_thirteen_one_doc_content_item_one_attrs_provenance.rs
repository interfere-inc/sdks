pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum TimelineEventContentThirteenOneDocContentItemOneAttrsProvenance {
        Value(serde_json::Value),
}

impl TimelineEventContentThirteenOneDocContentItemOneAttrsProvenance {
    pub fn is_value(&self) -> bool {
        matches!(self, Self::Value(_))
    }


    pub fn as_value(&self) -> Option<&serde_json::Value> {
        match self {
                    Self::Value(value) => Some(value),
                }
    }

    pub fn into_value(self) -> Option<serde_json::Value> {
        match self {
                    Self::Value(value) => Some(value),
                }
    }
}
