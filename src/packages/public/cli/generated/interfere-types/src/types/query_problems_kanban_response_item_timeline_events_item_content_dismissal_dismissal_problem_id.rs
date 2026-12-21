pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdKind,
    #[serde(rename = "problemId")]
    #[serde(default)]
    pub problem_id: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdKind>,
    problem_id: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn problem_id(mut self, value: impl Into<String>) -> Self {
        self.problem_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdBuilder::kind)
    /// - [`problem_id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemIdBuilder::problem_id)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissalDismissalProblemId {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            problem_id: self.problem_id.ok_or_else(|| BuildError::missing_field("problem_id"))?,
        })
    }
}
