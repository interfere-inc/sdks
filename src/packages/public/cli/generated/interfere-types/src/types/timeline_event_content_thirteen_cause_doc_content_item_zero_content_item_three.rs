pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(transparent)]
pub struct TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree {
    pub r#type: Option<serde_json::Value>,
}

impl TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree {
    pub fn builder() -> TimelineEventContentThirteenCauseDocContentItemZeroContentItemThreeBuilder {
        <TimelineEventContentThirteenCauseDocContentItemZeroContentItemThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCauseDocContentItemZeroContentItemThreeBuilder {
    r#type: Option<serde_json::Value>,
}

impl TimelineEventContentThirteenCauseDocContentItemZeroContentItemThreeBuilder {
    pub fn r#type(mut self, value: serde_json::Value) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree`].
    pub fn build(self) -> Result<TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree, BuildError> {
        Ok(TimelineEventContentThirteenCauseDocContentItemZeroContentItemThree {
            r#type: self.r#type,
        })
    }
}
