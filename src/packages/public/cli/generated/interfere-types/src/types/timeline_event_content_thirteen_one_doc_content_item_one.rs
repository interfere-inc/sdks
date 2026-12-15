pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimelineEventContentThirteenOneDocContentItemOne {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attrs: Option<TimelineEventContentThirteenOneDocContentItemOneAttrs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<TimelineEventContentThirteenOneDocContentItemOneContentItem>>,
    pub r#type: TimelineEventContentThirteenOneDocContentItemOneType,
}

impl TimelineEventContentThirteenOneDocContentItemOne {
    pub fn builder() -> TimelineEventContentThirteenOneDocContentItemOneBuilder {
        <TimelineEventContentThirteenOneDocContentItemOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenOneDocContentItemOneBuilder {
    attrs: Option<TimelineEventContentThirteenOneDocContentItemOneAttrs>,
    content: Option<Vec<TimelineEventContentThirteenOneDocContentItemOneContentItem>>,
    r#type: Option<TimelineEventContentThirteenOneDocContentItemOneType>,
}

impl TimelineEventContentThirteenOneDocContentItemOneBuilder {
    pub fn attrs(mut self, value: TimelineEventContentThirteenOneDocContentItemOneAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn content(mut self, value: Vec<TimelineEventContentThirteenOneDocContentItemOneContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: TimelineEventContentThirteenOneDocContentItemOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenOneDocContentItemOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TimelineEventContentThirteenOneDocContentItemOneBuilder::r#type)
    pub fn build(self) -> Result<TimelineEventContentThirteenOneDocContentItemOne, BuildError> {
        Ok(TimelineEventContentThirteenOneDocContentItemOne {
            attrs: self.attrs,
            content: self.content,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
