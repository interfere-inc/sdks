pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct TimelineEventContentThirteen {
    pub release: Option<TimelineEventContentThirteenRelease>,
}

impl TimelineEventContentThirteen {
    pub fn builder() -> TimelineEventContentThirteenBuilder {
        <TimelineEventContentThirteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenBuilder {
    release: Option<TimelineEventContentThirteenRelease>,
}

impl TimelineEventContentThirteenBuilder {
    pub fn release(mut self, value: TimelineEventContentThirteenRelease) -> Self {
        self.release = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteen`].
    pub fn build(self) -> Result<TimelineEventContentThirteen, BuildError> {
        Ok(TimelineEventContentThirteen {
            release: self.release,
        })
    }
}
