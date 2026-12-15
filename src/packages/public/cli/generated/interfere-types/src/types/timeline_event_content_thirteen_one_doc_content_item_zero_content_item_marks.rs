pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub marks: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<serde_json::Value>,
}

impl TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks {
    pub fn builder() -> TimelineEventContentThirteenOneDocContentItemZeroContentItemMarksBuilder {
        <TimelineEventContentThirteenOneDocContentItemZeroContentItemMarksBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenOneDocContentItemZeroContentItemMarksBuilder {
    marks: Option<serde_json::Value>,
    text: Option<serde_json::Value>,
    r#type: Option<serde_json::Value>,
}

impl TimelineEventContentThirteenOneDocContentItemZeroContentItemMarksBuilder {
    pub fn marks(mut self, value: serde_json::Value) -> Self {
        self.marks = Some(value);
        self
    }

    pub fn text(mut self, value: serde_json::Value) -> Self {
        self.text = Some(value);
        self
    }

    pub fn r#type(mut self, value: serde_json::Value) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks`].
    pub fn build(self) -> Result<TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks, BuildError> {
        Ok(TimelineEventContentThirteenOneDocContentItemZeroContentItemMarks {
            marks: self.marks,
            text: self.text,
            r#type: self.r#type,
        })
    }
}
