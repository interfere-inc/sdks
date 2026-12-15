pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId {
    #[serde(rename = "attemptId")]
    #[serde(default)]
    pub attempt_id: String,
    pub state: QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdState,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder {
    attempt_id: Option<String>,
    state: Option<QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdState>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder {
    pub fn attempt_id(mut self, value: impl Into<String>) -> Self {
        self.attempt_id = Some(value.into());
        self
    }

    pub fn state(mut self, value: QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdState) -> Self {
        self.state = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attempt_id`](QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder::attempt_id)
    /// - [`state`](QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptIdBuilder::state)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId {
            attempt_id: self.attempt_id.ok_or_else(|| BuildError::missing_field("attempt_id"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
        })
    }
}
