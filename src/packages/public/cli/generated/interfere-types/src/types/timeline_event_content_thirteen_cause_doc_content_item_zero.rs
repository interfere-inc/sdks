pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimelineEventContentThirteenCauseDocContentItemZero {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<TimelineEventContentThirteenCauseDocContentItemZeroContentItem>>,
    pub r#type: TimelineEventContentThirteenCauseDocContentItemZeroType,
}

impl TimelineEventContentThirteenCauseDocContentItemZero {
    pub fn builder() -> TimelineEventContentThirteenCauseDocContentItemZeroBuilder {
        <TimelineEventContentThirteenCauseDocContentItemZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCauseDocContentItemZeroBuilder {
    content: Option<Vec<TimelineEventContentThirteenCauseDocContentItemZeroContentItem>>,
    r#type: Option<TimelineEventContentThirteenCauseDocContentItemZeroType>,
}

impl TimelineEventContentThirteenCauseDocContentItemZeroBuilder {
    pub fn content(mut self, value: Vec<TimelineEventContentThirteenCauseDocContentItemZeroContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: TimelineEventContentThirteenCauseDocContentItemZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCauseDocContentItemZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TimelineEventContentThirteenCauseDocContentItemZeroBuilder::r#type)
    pub fn build(self) -> Result<TimelineEventContentThirteenCauseDocContentItemZero, BuildError> {
        Ok(TimelineEventContentThirteenCauseDocContentItemZero {
            content: self.content,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
