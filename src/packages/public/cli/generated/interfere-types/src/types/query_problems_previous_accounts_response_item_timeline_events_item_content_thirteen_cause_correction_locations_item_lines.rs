pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<serde_json::Value>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLinesBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLinesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLinesBuilder {
    start: Option<serde_json::Value>,
    end: Option<serde_json::Value>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLinesBuilder {
    pub fn start(mut self, value: serde_json::Value) -> Self {
        self.start = Some(value);
        self
    }

    pub fn end(mut self, value: serde_json::Value) -> Self {
        self.end = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines`].
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines {
            start: self.start,
            end: self.end,
        })
    }
}
