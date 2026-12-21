pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChart {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chart: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagram: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagram>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub doc: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDoc>,
    #[serde(rename = "compactText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compact_text: Option<String>,
    #[serde(rename = "seenAgain")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seen_again: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartSeenAgain>,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub version: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChart {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentChartBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentChartBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentChartBuilder {
    chart: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChart>,
    diagram: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagram>,
    doc: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDoc>,
    compact_text: Option<String>,
    seen_again: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChartSeenAgain>,
    text: Option<String>,
    version: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentChartBuilder {
    pub fn chart(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartChart) -> Self {
        self.chart = Some(value);
        self
    }

    pub fn diagram(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDiagram) -> Self {
        self.diagram = Some(value);
        self
    }

    pub fn doc(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartDoc) -> Self {
        self.doc = Some(value);
        self
    }

    pub fn compact_text(mut self, value: impl Into<String>) -> Self {
        self.compact_text = Some(value.into());
        self
    }

    pub fn seen_again(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentChartSeenAgain) -> Self {
        self.seen_again = Some(value);
        self
    }

    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentChart`].
    /// This method will fail if any of the following fields are not set:
    /// - [`text`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartBuilder::text)
    /// - [`version`](QueryProblemsKanbanResponseItemTimelineEventsItemContentChartBuilder::version)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentChart, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentChart {
            chart: self.chart,
            diagram: self.diagram,
            doc: self.doc,
            compact_text: self.compact_text,
            seen_again: self.seen_again,
            text: self.text.ok_or_else(|| BuildError::missing_field("text"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
