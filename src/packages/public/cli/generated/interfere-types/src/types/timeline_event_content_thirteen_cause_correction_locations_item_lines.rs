pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TimelineEventContentThirteenCauseCorrectionLocationsItemLines {
    #[serde(default)]
    pub start: i64,
    #[serde(default)]
    pub end: i64,
}

impl TimelineEventContentThirteenCauseCorrectionLocationsItemLines {
    pub fn builder() -> TimelineEventContentThirteenCauseCorrectionLocationsItemLinesBuilder {
        <TimelineEventContentThirteenCauseCorrectionLocationsItemLinesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCauseCorrectionLocationsItemLinesBuilder {
    start: Option<i64>,
    end: Option<i64>,
}

impl TimelineEventContentThirteenCauseCorrectionLocationsItemLinesBuilder {
    pub fn start(mut self, value: i64) -> Self {
        self.start = Some(value);
        self
    }

    pub fn end(mut self, value: i64) -> Self {
        self.end = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCauseCorrectionLocationsItemLines`].
    /// This method will fail if any of the following fields are not set:
    /// - [`start`](TimelineEventContentThirteenCauseCorrectionLocationsItemLinesBuilder::start)
    /// - [`end`](TimelineEventContentThirteenCauseCorrectionLocationsItemLinesBuilder::end)
    pub fn build(self) -> Result<TimelineEventContentThirteenCauseCorrectionLocationsItemLines, BuildError> {
        Ok(TimelineEventContentThirteenCauseCorrectionLocationsItemLines {
            start: self.start.ok_or_else(|| BuildError::missing_field("start"))?,
            end: self.end.ok_or_else(|| BuildError::missing_field("end"))?,
        })
    }
}
