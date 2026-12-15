pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TimelineEventContentThirteenCauseCorrectionLocationsItem {
    #[serde(default)]
    pub repository: String,
    #[serde(default)]
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lines: Option<TimelineEventContentThirteenCauseCorrectionLocationsItemLines>,
}

impl TimelineEventContentThirteenCauseCorrectionLocationsItem {
    pub fn builder() -> TimelineEventContentThirteenCauseCorrectionLocationsItemBuilder {
        <TimelineEventContentThirteenCauseCorrectionLocationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCauseCorrectionLocationsItemBuilder {
    repository: Option<String>,
    path: Option<String>,
    lines: Option<TimelineEventContentThirteenCauseCorrectionLocationsItemLines>,
}

impl TimelineEventContentThirteenCauseCorrectionLocationsItemBuilder {
    pub fn repository(mut self, value: impl Into<String>) -> Self {
        self.repository = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn lines(mut self, value: TimelineEventContentThirteenCauseCorrectionLocationsItemLines) -> Self {
        self.lines = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCauseCorrectionLocationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`repository`](TimelineEventContentThirteenCauseCorrectionLocationsItemBuilder::repository)
    /// - [`path`](TimelineEventContentThirteenCauseCorrectionLocationsItemBuilder::path)
    pub fn build(self) -> Result<TimelineEventContentThirteenCauseCorrectionLocationsItem, BuildError> {
        Ok(TimelineEventContentThirteenCauseCorrectionLocationsItem {
            repository: self.repository.ok_or_else(|| BuildError::missing_field("repository"))?,
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            lines: self.lines,
        })
    }
}
