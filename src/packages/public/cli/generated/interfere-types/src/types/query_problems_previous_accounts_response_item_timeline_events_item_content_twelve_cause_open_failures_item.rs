pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItem {
    #[serde(rename = "traceId")]
    #[serde(default)]
    pub trace_id: String,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItem {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItemBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItemBuilder {
    trace_id: Option<String>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItemBuilder {
    pub fn trace_id(mut self, value: impl Into<String>) -> Self {
        self.trace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trace_id`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItemBuilder::trace_id)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItem, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentTwelveCauseOpenFailuresItem {
            trace_id: self.trace_id.ok_or_else(|| BuildError::missing_field("trace_id"))?,
        })
    }
}
