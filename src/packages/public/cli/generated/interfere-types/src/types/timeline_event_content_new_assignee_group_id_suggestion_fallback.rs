pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimelineEventContentNewAssigneeGroupIdSuggestionFallback {
    pub step: TimelineEventContentNewAssigneeGroupIdSuggestionFallbackStep,
    #[serde(default)]
    pub evidence: String,
}

impl TimelineEventContentNewAssigneeGroupIdSuggestionFallback {
    pub fn builder() -> TimelineEventContentNewAssigneeGroupIdSuggestionFallbackBuilder {
        <TimelineEventContentNewAssigneeGroupIdSuggestionFallbackBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentNewAssigneeGroupIdSuggestionFallbackBuilder {
    step: Option<TimelineEventContentNewAssigneeGroupIdSuggestionFallbackStep>,
    evidence: Option<String>,
}

impl TimelineEventContentNewAssigneeGroupIdSuggestionFallbackBuilder {
    pub fn step(mut self, value: TimelineEventContentNewAssigneeGroupIdSuggestionFallbackStep) -> Self {
        self.step = Some(value);
        self
    }

    pub fn evidence(mut self, value: impl Into<String>) -> Self {
        self.evidence = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentNewAssigneeGroupIdSuggestionFallback`].
    /// This method will fail if any of the following fields are not set:
    /// - [`step`](TimelineEventContentNewAssigneeGroupIdSuggestionFallbackBuilder::step)
    /// - [`evidence`](TimelineEventContentNewAssigneeGroupIdSuggestionFallbackBuilder::evidence)
    pub fn build(self) -> Result<TimelineEventContentNewAssigneeGroupIdSuggestionFallback, BuildError> {
        Ok(TimelineEventContentNewAssigneeGroupIdSuggestionFallback {
            step: self.step.ok_or_else(|| BuildError::missing_field("step"))?,
            evidence: self.evidence.ok_or_else(|| BuildError::missing_field("evidence"))?,
        })
    }
}
