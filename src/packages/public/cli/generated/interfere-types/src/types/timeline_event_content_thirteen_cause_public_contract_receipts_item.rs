pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TimelineEventContentThirteenCausePublicContractReceiptsItem {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "contentDigest")]
    #[serde(default)]
    pub content_digest: String,
}

impl TimelineEventContentThirteenCausePublicContractReceiptsItem {
    pub fn builder() -> TimelineEventContentThirteenCausePublicContractReceiptsItemBuilder {
        <TimelineEventContentThirteenCausePublicContractReceiptsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCausePublicContractReceiptsItemBuilder {
    id: Option<String>,
    content_digest: Option<String>,
}

impl TimelineEventContentThirteenCausePublicContractReceiptsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn content_digest(mut self, value: impl Into<String>) -> Self {
        self.content_digest = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCausePublicContractReceiptsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](TimelineEventContentThirteenCausePublicContractReceiptsItemBuilder::id)
    /// - [`content_digest`](TimelineEventContentThirteenCausePublicContractReceiptsItemBuilder::content_digest)
    pub fn build(self) -> Result<TimelineEventContentThirteenCausePublicContractReceiptsItem, BuildError> {
        Ok(TimelineEventContentThirteenCausePublicContractReceiptsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            content_digest: self.content_digest.ok_or_else(|| BuildError::missing_field("content_digest"))?,
        })
    }
}
