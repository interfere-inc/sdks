pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrection>,
    pub doc: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDoc,
    /// A short title for this block, around 30 characters. Name what the block tells the reader, not the investigation stage. The card truncates what does not fit, so a longer title costs the tail of the label and nothing else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub version: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionBuilder {
    correction: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrection>,
    doc: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDoc>,
    title: Option<String>,
    version: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionBuilder {
    pub fn correction(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionCorrection) -> Self {
        self.correction = Some(value);
        self
    }

    pub fn doc(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionDoc) -> Self {
        self.doc = Some(value);
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection`].
    /// This method will fail if any of the following fields are not set:
    /// - [`doc`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionBuilder::doc)
    /// - [`version`](QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrectionBuilder::version)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection {
            correction: self.correction,
            doc: self.doc.ok_or_else(|| BuildError::missing_field("doc"))?,
            title: self.title,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
