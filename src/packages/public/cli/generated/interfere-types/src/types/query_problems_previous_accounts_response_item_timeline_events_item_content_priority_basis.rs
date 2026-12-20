pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasis {
    #[serde(rename = "activeUsers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_users: Option<i64>,
    #[serde(rename = "affectedUsers")]
    #[serde(default)]
    pub affected_users: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurrences: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub share: Option<f64>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasis {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasisBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasisBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasisBuilder {
    active_users: Option<i64>,
    affected_users: Option<i64>,
    occurrences: Option<i64>,
    share: Option<f64>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasisBuilder {
    pub fn active_users(mut self, value: i64) -> Self {
        self.active_users = Some(value);
        self
    }

    pub fn affected_users(mut self, value: i64) -> Self {
        self.affected_users = Some(value);
        self
    }

    pub fn occurrences(mut self, value: i64) -> Self {
        self.occurrences = Some(value);
        self
    }

    pub fn share(mut self, value: f64) -> Self {
        self.share = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasis`].
    /// This method will fail if any of the following fields are not set:
    /// - [`affected_users`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasisBuilder::affected_users)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasis, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentPriorityBasis {
            active_users: self.active_users,
            affected_users: self.affected_users.ok_or_else(|| BuildError::missing_field("affected_users"))?,
            occurrences: self.occurrences,
            share: self.share,
        })
    }
}
