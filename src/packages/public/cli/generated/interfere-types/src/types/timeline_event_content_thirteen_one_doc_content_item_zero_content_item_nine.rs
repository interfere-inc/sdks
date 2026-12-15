pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TimelineEventContentThirteenOneDocContentItemZeroContentItemNine {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attrs: Option<serde_json::Value>,
}

impl TimelineEventContentThirteenOneDocContentItemZeroContentItemNine {
    pub fn builder() -> TimelineEventContentThirteenOneDocContentItemZeroContentItemNineBuilder {
        <TimelineEventContentThirteenOneDocContentItemZeroContentItemNineBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenOneDocContentItemZeroContentItemNineBuilder {
    r#type: Option<serde_json::Value>,
    attrs: Option<serde_json::Value>,
}

impl TimelineEventContentThirteenOneDocContentItemZeroContentItemNineBuilder {
    pub fn r#type(mut self, value: serde_json::Value) -> Self {
        self.r#type = Some(value);
        self
    }

    pub fn attrs(mut self, value: serde_json::Value) -> Self {
        self.attrs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenOneDocContentItemZeroContentItemNine`].
    pub fn build(self) -> Result<TimelineEventContentThirteenOneDocContentItemZeroContentItemNine, BuildError> {
        Ok(TimelineEventContentThirteenOneDocContentItemZeroContentItemNine {
            r#type: self.r#type,
            attrs: self.attrs,
        })
    }
}
