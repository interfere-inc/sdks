pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne {
    pub doc: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDoc,
    #[serde(default)]
    pub version: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneBuilder {
    doc: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDoc>,
    version: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneBuilder {
    pub fn doc(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneDoc) -> Self {
        self.doc = Some(value);
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`doc`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneBuilder::doc)
    /// - [`version`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOneBuilder::version)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenOne {
            doc: self.doc.ok_or_else(|| BuildError::missing_field("doc"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
