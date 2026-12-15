pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimelineEventContentThirteenOneDocContentItemZero {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<TimelineEventContentThirteenOneDocContentItemZeroContentItem>>,
    pub r#type: TimelineEventContentThirteenOneDocContentItemZeroType,
}

impl TimelineEventContentThirteenOneDocContentItemZero {
    pub fn builder() -> TimelineEventContentThirteenOneDocContentItemZeroBuilder {
        <TimelineEventContentThirteenOneDocContentItemZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenOneDocContentItemZeroBuilder {
    content: Option<Vec<TimelineEventContentThirteenOneDocContentItemZeroContentItem>>,
    r#type: Option<TimelineEventContentThirteenOneDocContentItemZeroType>,
}

impl TimelineEventContentThirteenOneDocContentItemZeroBuilder {
    pub fn content(mut self, value: Vec<TimelineEventContentThirteenOneDocContentItemZeroContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: TimelineEventContentThirteenOneDocContentItemZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenOneDocContentItemZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TimelineEventContentThirteenOneDocContentItemZeroBuilder::r#type)
    pub fn build(self) -> Result<TimelineEventContentThirteenOneDocContentItemZero, BuildError> {
        Ok(TimelineEventContentThirteenOneDocContentItemZero {
            content: self.content,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
