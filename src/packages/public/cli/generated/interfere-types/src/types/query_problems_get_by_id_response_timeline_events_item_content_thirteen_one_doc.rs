pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDoc {
    #[serde(default)]
    pub content: Vec<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItem>,
    pub r#type: QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocType,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDoc {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocBuilder {
    content: Option<Vec<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItem>>,
    r#type: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocType>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocBuilder {
    pub fn content(mut self, value: Vec<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocContentItem>) -> Self {
        self.content = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDoc`].
    /// This method will fail if any of the following fields are not set:
    /// - [`content`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocBuilder::content)
    /// - [`r#type`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDocBuilder::r#type)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDoc, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDoc {
            content: self.content.ok_or_else(|| BuildError::missing_field("content"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
