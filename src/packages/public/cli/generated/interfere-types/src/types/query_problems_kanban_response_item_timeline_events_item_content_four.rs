pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFour {
    pub doc: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDoc,
    #[serde(default)]
    pub version: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFour {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentFourBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentFourBuilder {
    doc: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDoc>,
    version: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentFourBuilder {
    pub fn doc(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentFourDoc) -> Self {
        self.doc = Some(value);
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`doc`](QueryProblemsKanbanResponseItemTimelineEventsItemContentFourBuilder::doc)
    /// - [`version`](QueryProblemsKanbanResponseItemTimelineEventsItemContentFourBuilder::version)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentFour, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentFour {
            doc: self.doc.ok_or_else(|| BuildError::missing_field("doc"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
