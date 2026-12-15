pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
#[serde(transparent)]
pub struct TimelineEventContentFourteen {
    pub release: Option<TimelineEventContentFourteenRelease>,
}

impl TimelineEventContentFourteen {
    pub fn builder() -> TimelineEventContentFourteenBuilder {
        <TimelineEventContentFourteenBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentFourteenBuilder {
    release: Option<TimelineEventContentFourteenRelease>,
}

impl TimelineEventContentFourteenBuilder {
    pub fn release(mut self, value: TimelineEventContentFourteenRelease) -> Self {
        self.release = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentFourteen`].
    pub fn build(self) -> Result<TimelineEventContentFourteen, BuildError> {
        Ok(TimelineEventContentFourteen {
            release: self.release,
        })
    }
}
