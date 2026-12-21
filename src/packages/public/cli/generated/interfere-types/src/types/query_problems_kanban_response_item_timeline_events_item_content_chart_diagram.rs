pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagram {
    #[serde(default)]
    pub alt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    #[serde(default)]
    pub source: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagram {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagramBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagramBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagramBuilder {
    alt: Option<String>,
    caption: Option<String>,
    source: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagramBuilder {
    pub fn alt(mut self, value: impl Into<String>) -> Self {
        self.alt = Some(value.into());
        self
    }

    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagram`].
    /// This method will fail if any of the following fields are not set:
    /// - [`alt`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagramBuilder::alt)
    /// - [`source`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagramBuilder::source)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagram, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagram {
            alt: self.alt.ok_or_else(|| BuildError::missing_field("alt"))?,
            caption: self.caption,
            source: self.source.ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
