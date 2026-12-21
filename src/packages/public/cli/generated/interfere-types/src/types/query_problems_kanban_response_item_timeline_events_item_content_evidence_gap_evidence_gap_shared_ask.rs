pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAsk {
    #[serde(rename = "problemId")]
    #[serde(default)]
    pub problem_id: String,
    #[serde(default)]
    pub sequence: i64,
    #[serde(rename = "requestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAsk {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAskBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAskBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAskBuilder {
    problem_id: Option<String>,
    sequence: Option<i64>,
    request_id: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAskBuilder {
    pub fn problem_id(mut self, value: impl Into<String>) -> Self {
        self.problem_id = Some(value.into());
        self
    }

    pub fn sequence(mut self, value: i64) -> Self {
        self.sequence = Some(value);
        self
    }

    pub fn request_id(mut self, value: impl Into<String>) -> Self {
        self.request_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAsk`].
    /// This method will fail if any of the following fields are not set:
    /// - [`problem_id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAskBuilder::problem_id)
    /// - [`sequence`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAskBuilder::sequence)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAsk, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSharedAsk {
            problem_id: self.problem_id.ok_or_else(|| BuildError::missing_field("problem_id"))?,
            sequence: self.sequence.ok_or_else(|| BuildError::missing_field("sequence"))?,
            request_id: self.request_id,
        })
    }
}
