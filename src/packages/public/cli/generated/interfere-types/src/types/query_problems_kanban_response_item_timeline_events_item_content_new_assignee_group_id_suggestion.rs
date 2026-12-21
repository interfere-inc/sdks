pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestion {
    #[serde(default)]
    pub version: String,
    #[serde(rename = "suggestionId")]
    #[serde(default)]
    pub suggestion_id: String,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub confidence: f64,
    #[serde(default)]
    pub signals: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionSignalsItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestion {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionBuilder {
    version: Option<String>,
    suggestion_id: Option<String>,
    confidence: Option<f64>,
    signals: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionSignalsItem>>,
    fallback: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionBuilder {
    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn suggestion_id(mut self, value: impl Into<String>) -> Self {
        self.suggestion_id = Some(value.into());
        self
    }

    pub fn confidence(mut self, value: f64) -> Self {
        self.confidence = Some(value);
        self
    }

    pub fn signals(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionSignalsItem>) -> Self {
        self.signals = Some(value);
        self
    }

    pub fn fallback(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback) -> Self {
        self.fallback = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestion`].
    /// This method will fail if any of the following fields are not set:
    /// - [`version`](QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionBuilder::version)
    /// - [`suggestion_id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionBuilder::suggestion_id)
    /// - [`confidence`](QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionBuilder::confidence)
    /// - [`signals`](QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionBuilder::signals)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestion, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestion {
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
            suggestion_id: self.suggestion_id.ok_or_else(|| BuildError::missing_field("suggestion_id"))?,
            confidence: self.confidence.ok_or_else(|| BuildError::missing_field("confidence"))?,
            signals: self.signals.ok_or_else(|| BuildError::missing_field("signals"))?,
            fallback: self.fallback,
        })
    }
}
