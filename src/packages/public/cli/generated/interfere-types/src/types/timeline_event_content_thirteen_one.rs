pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TimelineEventContentThirteenOne {
    pub doc: TimelineEventContentThirteenOneDoc,
    #[serde(default)]
    pub version: String,
}

impl TimelineEventContentThirteenOne {
    pub fn builder() -> TimelineEventContentThirteenOneBuilder {
        <TimelineEventContentThirteenOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenOneBuilder {
    doc: Option<TimelineEventContentThirteenOneDoc>,
    version: Option<String>,
}

impl TimelineEventContentThirteenOneBuilder {
    pub fn doc(mut self, value: TimelineEventContentThirteenOneDoc) -> Self {
        self.doc = Some(value);
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`doc`](TimelineEventContentThirteenOneBuilder::doc)
    /// - [`version`](TimelineEventContentThirteenOneBuilder::version)
    pub fn build(self) -> Result<TimelineEventContentThirteenOne, BuildError> {
        Ok(TimelineEventContentThirteenOne {
            doc: self.doc.ok_or_else(|| BuildError::missing_field("doc"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
