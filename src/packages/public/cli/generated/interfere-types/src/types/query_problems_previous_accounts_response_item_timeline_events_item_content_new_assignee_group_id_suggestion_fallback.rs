pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
    pub step: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep,
    #[serde(default)]
    pub evidence: String,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
    step: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep>,
    evidence: Option<String>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder {
    pub fn step(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackStep) -> Self {
        self.step = Some(value);
        self
    }

    pub fn evidence(mut self, value: impl Into<String>) -> Self {
        self.evidence = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback`].
    /// This method will fail if any of the following fields are not set:
    /// - [`step`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder::step)
    /// - [`evidence`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallbackBuilder::evidence)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentNewAssigneeGroupIdSuggestionFallback {
            step: self.step.ok_or_else(|| BuildError::missing_field("step"))?,
            evidence: self.evidence.ok_or_else(|| BuildError::missing_field("evidence"))?,
        })
    }
}
