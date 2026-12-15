pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItem {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "contentDigest")]
    #[serde(default)]
    pub content_digest: String,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItem {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItemBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItemBuilder {
    id: Option<String>,
    content_digest: Option<String>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn content_digest(mut self, value: impl Into<String>) -> Self {
        self.content_digest = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItemBuilder::id)
    /// - [`content_digest`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItemBuilder::content_digest)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItem, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCausePublicContractReceiptsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            content_digest: self.content_digest.ok_or_else(|| BuildError::missing_field("content_digest"))?,
        })
    }
}
