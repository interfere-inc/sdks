pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimelineEventContentThirteenCauseDoc {
    #[serde(default)]
    pub content: Vec<TimelineEventContentThirteenCauseDocContentItem>,
    pub r#type: TimelineEventContentThirteenCauseDocType,
}

impl TimelineEventContentThirteenCauseDoc {
    pub fn builder() -> TimelineEventContentThirteenCauseDocBuilder {
        <TimelineEventContentThirteenCauseDocBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCauseDocBuilder {
    content: Option<Vec<TimelineEventContentThirteenCauseDocContentItem>>,
    r#type: Option<TimelineEventContentThirteenCauseDocType>,
}

impl TimelineEventContentThirteenCauseDocBuilder {
    pub fn content(mut self, value: Vec<TimelineEventContentThirteenCauseDocContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: TimelineEventContentThirteenCauseDocType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCauseDoc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](TimelineEventContentThirteenCauseDocBuilder::content)
    /// - [`r#type`](TimelineEventContentThirteenCauseDocBuilder::r#type)
    pub fn build(self) -> Result<TimelineEventContentThirteenCauseDoc, BuildError> {
        Ok(TimelineEventContentThirteenCauseDoc {
            content: self.content.ok_or_else(|| BuildError::missing_field("content"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
