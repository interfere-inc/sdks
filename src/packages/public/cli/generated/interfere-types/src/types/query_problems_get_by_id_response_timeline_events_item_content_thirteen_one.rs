pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne {
    pub doc: QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDoc,
    #[serde(default)]
    pub version: String,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneBuilder {
    doc: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDoc>,
    version: Option<String>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneBuilder {
    pub fn doc(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneDoc) -> Self {
        self.doc = Some(value);
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`doc`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneBuilder::doc)
    /// - [`version`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOneBuilder::version)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenOne {
            doc: self.doc.ok_or_else(|| BuildError::missing_field("doc"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
