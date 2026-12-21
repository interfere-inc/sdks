pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
    pub step: QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep,
    #[serde(default)]
    pub evidence: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
    step: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep>,
    evidence: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
    pub fn step(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep) -> Self {
        self.step = Some(value);
        self
    }

    pub fn evidence(mut self, value: impl Into<String>) -> Self {
        self.evidence = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback`].
    /// This method will fail if any of the following fields are not set:
    /// - [`step`](QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder::step)
    /// - [`evidence`](QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder::evidence)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
            step: self.step.ok_or_else(|| BuildError::missing_field("step"))?,
            evidence: self.evidence.ok_or_else(|| BuildError::missing_field("evidence"))?,
        })
    }
}
