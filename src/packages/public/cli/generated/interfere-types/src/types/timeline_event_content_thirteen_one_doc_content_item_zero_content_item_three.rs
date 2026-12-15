pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(transparent)]
pub struct TimelineEventContentThirteenOneDocContentItemZeroContentItemThree {
    pub r#type: Option<serde_json::Value>,
}

impl TimelineEventContentThirteenOneDocContentItemZeroContentItemThree {
    pub fn builder() -> TimelineEventContentThirteenOneDocContentItemZeroContentItemThreeBuilder {
        <TimelineEventContentThirteenOneDocContentItemZeroContentItemThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenOneDocContentItemZeroContentItemThreeBuilder {
    r#type: Option<serde_json::Value>,
}

impl TimelineEventContentThirteenOneDocContentItemZeroContentItemThreeBuilder {
    pub fn r#type(mut self, value: serde_json::Value) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenOneDocContentItemZeroContentItemThree`].
    pub fn build(self) -> Result<TimelineEventContentThirteenOneDocContentItemZeroContentItemThree, BuildError> {
        Ok(TimelineEventContentThirteenOneDocContentItemZeroContentItemThree {
            r#type: self.r#type,
        })
    }
}
