pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentAction {
    pub action: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionAction,
    pub role: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionRole,
    #[serde(rename = "otherProblemId")]
    #[serde(default)]
    pub other_problem_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub basis: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBasis>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentAction {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBuilder {
    action: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionAction>,
    role: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionRole>,
    other_problem_id: Option<String>,
    basis: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBasis>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBuilder {
    pub fn action(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionAction) -> Self {
        self.action = Some(value);
        self
    }

    pub fn role(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionRole) -> Self {
        self.role = Some(value);
        self
    }

    pub fn other_problem_id(mut self, value: impl Into<String>) -> Self {
        self.other_problem_id = Some(value.into());
        self
    }

    pub fn basis(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBasis) -> Self {
        self.basis = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentAction`].
    /// This method will fail if any of the following fields are not set:
    /// - [`action`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBuilder::action)
    /// - [`role`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBuilder::role)
    /// - [`other_problem_id`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionBuilder::other_problem_id)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentAction, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentAction {
            action: self.action.ok_or_else(|| BuildError::missing_field("action"))?,
            role: self.role.ok_or_else(|| BuildError::missing_field("role"))?,
            other_problem_id: self.other_problem_id.ok_or_else(|| BuildError::missing_field("other_problem_id"))?,
            basis: self.basis,
        })
    }
}
