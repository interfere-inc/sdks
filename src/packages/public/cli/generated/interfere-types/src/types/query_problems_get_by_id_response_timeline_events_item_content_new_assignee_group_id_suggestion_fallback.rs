pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
    pub step: QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep,
    #[serde(default)]
    pub evidence: String,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
    step: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep>,
    evidence: Option<String>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
    pub fn step(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep) -> Self {
        self.step = Some(value);
        self
    }

    pub fn evidence(mut self, value: impl Into<String>) -> Self {
        self.evidence = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback`].
    /// This method will fail if any of the following fields are not set:
    /// - [`step`](QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder::step)
    /// - [`evidence`](QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder::evidence)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
            step: self.step.ok_or_else(|| BuildError::missing_field("step"))?,
            evidence: self.evidence.ok_or_else(|| BuildError::missing_field("evidence"))?,
        })
    }
}
