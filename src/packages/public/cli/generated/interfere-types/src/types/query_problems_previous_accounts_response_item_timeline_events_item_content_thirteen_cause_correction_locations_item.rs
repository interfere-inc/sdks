pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem {
    #[serde(default)]
    pub repository: String,
    #[serde(default)]
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemBuilder {
    repository: Option<String>,
    path: Option<String>,
    lines: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemBuilder {
    pub fn repository(mut self, value: impl Into<String>) -> Self {
        self.repository = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn lines(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemLines) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`repository`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemBuilder::repository)
    /// - [`path`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItemBuilder::path)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrectionLocationsItem {
            repository: self.repository.ok_or_else(|| BuildError::missing_field("repository"))?,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            lines: self.lines,
        })
    }
}
