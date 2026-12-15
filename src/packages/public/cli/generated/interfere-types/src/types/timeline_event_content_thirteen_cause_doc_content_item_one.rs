pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimelineEventContentThirteenCauseDocContentItemOne {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attrs: Option<TimelineEventContentThirteenCauseDocContentItemOneAttrs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<Vec<TimelineEventContentThirteenCauseDocContentItemOneContentItem>>,
    pub r#type: TimelineEventContentThirteenCauseDocContentItemOneType,
}

impl TimelineEventContentThirteenCauseDocContentItemOne {
    pub fn builder() -> TimelineEventContentThirteenCauseDocContentItemOneBuilder {
        <TimelineEventContentThirteenCauseDocContentItemOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCauseDocContentItemOneBuilder {
    attrs: Option<TimelineEventContentThirteenCauseDocContentItemOneAttrs>,
    content: Option<Vec<TimelineEventContentThirteenCauseDocContentItemOneContentItem>>,
    r#type: Option<TimelineEventContentThirteenCauseDocContentItemOneType>,
}

impl TimelineEventContentThirteenCauseDocContentItemOneBuilder {
    pub fn attrs(mut self, value: TimelineEventContentThirteenCauseDocContentItemOneAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn content(mut self, value: Vec<TimelineEventContentThirteenCauseDocContentItemOneContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: TimelineEventContentThirteenCauseDocContentItemOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCauseDocContentItemOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#type`](TimelineEventContentThirteenCauseDocContentItemOneBuilder::r#type)
    pub fn build(self) -> Result<TimelineEventContentThirteenCauseDocContentItemOne, BuildError> {
        Ok(TimelineEventContentThirteenCauseDocContentItemOne {
            attrs: self.attrs,
            content: self.content,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
