pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItem {
    #[serde(rename = "traceId")]
    #[serde(default)]
    pub trace_id: String,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItem {
    pub fn builder() -> QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItemBuilder {
        <QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItemBuilder {
    trace_id: Option<String>,
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItemBuilder {
    pub fn trace_id(mut self, value: impl Into<String>) -> Self {
        self.trace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trace_id`](QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItemBuilder::trace_id)
    pub fn build(self) -> Result<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItem, BuildError> {
        Ok(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteenCauseOpenFailuresItem {
            trace_id: self.trace_id.ok_or_else(|| BuildError::missing_field("trace_id"))?,
        })
    }
}
