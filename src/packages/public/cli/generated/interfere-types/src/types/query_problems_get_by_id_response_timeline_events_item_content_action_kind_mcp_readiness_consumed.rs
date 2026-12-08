pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumed {
    #[serde(rename = "targetId")]
    #[serde(default)]
    pub target_id: String,
    #[serde(rename = "connectionId")]
    #[serde(default)]
    pub connection_id: String,
    #[serde(rename = "connectionRevision")]
    #[serde(default)]
    pub connection_revision: i64,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "verifiedAt")]
    #[serde(default)]
    pub verified_at: i64,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumed {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumedBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumedBuilder {
    target_id: Option<String>,
    connection_id: Option<String>,
    connection_revision: Option<i64>,
    verified_at: Option<i64>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumedBuilder {
    pub fn target_id(mut self, value: impl Into<String>) -> Self {
        self.target_id = Some(value.into());
        self
    }

    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    pub fn connection_revision(mut self, value: i64) -> Self {
        self.connection_revision = Some(value);
        self
    }

    pub fn verified_at(mut self, value: i64) -> Self {
        self.verified_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumed`].
    /// This method will fail if any of the following fields are not set:
    /// - [`target_id`](QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumedBuilder::target_id)
    /// - [`connection_id`](QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumedBuilder::connection_id)
    /// - [`connection_revision`](QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumedBuilder::connection_revision)
    /// - [`verified_at`](QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumedBuilder::verified_at)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumed, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentActionKindMcpReadinessConsumed {
            target_id: self.target_id.ok_or_else(|| BuildError::missing_field("target_id"))?,
            connection_id: self.connection_id.ok_or_else(|| BuildError::missing_field("connection_id"))?,
            connection_revision: self.connection_revision.ok_or_else(|| BuildError::missing_field("connection_revision"))?,
            verified_at: self.verified_at.ok_or_else(|| BuildError::missing_field("verified_at"))?,
        })
    }
}
