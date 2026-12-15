pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimelineEventContentThirteenOneDoc {
    #[serde(default)]
    pub content: Vec<TimelineEventContentThirteenOneDocContentItem>,
    pub r#type: TimelineEventContentThirteenOneDocType,
}

impl TimelineEventContentThirteenOneDoc {
    pub fn builder() -> TimelineEventContentThirteenOneDocBuilder {
        <TimelineEventContentThirteenOneDocBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenOneDocBuilder {
    content: Option<Vec<TimelineEventContentThirteenOneDocContentItem>>,
    r#type: Option<TimelineEventContentThirteenOneDocType>,
}

impl TimelineEventContentThirteenOneDocBuilder {
    pub fn content(mut self, value: Vec<TimelineEventContentThirteenOneDocContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: TimelineEventContentThirteenOneDocType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenOneDoc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](TimelineEventContentThirteenOneDocBuilder::content)
    /// - [`r#type`](TimelineEventContentThirteenOneDocBuilder::r#type)
    pub fn build(self) -> Result<TimelineEventContentThirteenOneDoc, BuildError> {
        Ok(TimelineEventContentThirteenOneDoc {
            content: self.content.ok_or_else(|| BuildError::missing_field("content"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
