pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimelineEventContentThirteenCauseCorrection {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supersedes: Option<String>,
    pub reason: TimelineEventContentThirteenCauseCorrectionReason,
    #[serde(default)]
    pub locations: Vec<TimelineEventContentThirteenCauseCorrectionLocationsItem>,
}

impl TimelineEventContentThirteenCauseCorrection {
    pub fn builder() -> TimelineEventContentThirteenCauseCorrectionBuilder {
        <TimelineEventContentThirteenCauseCorrectionBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCauseCorrectionBuilder {
    supersedes: Option<String>,
    reason: Option<TimelineEventContentThirteenCauseCorrectionReason>,
    locations: Option<Vec<TimelineEventContentThirteenCauseCorrectionLocationsItem>>,
}

impl TimelineEventContentThirteenCauseCorrectionBuilder {
    pub fn supersedes(mut self, value: impl Into<String>) -> Self {
        self.supersedes = Some(value.into());
        self
    }

    pub fn reason(mut self, value: TimelineEventContentThirteenCauseCorrectionReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn locations(mut self, value: Vec<TimelineEventContentThirteenCauseCorrectionLocationsItem>) -> Self {
        self.locations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCauseCorrection`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](TimelineEventContentThirteenCauseCorrectionBuilder::reason)
    /// - [`locations`](TimelineEventContentThirteenCauseCorrectionBuilder::locations)
    pub fn build(self) -> Result<TimelineEventContentThirteenCauseCorrection, BuildError> {
        Ok(TimelineEventContentThirteenCauseCorrection {
            supersedes: self.supersedes,
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            locations: self.locations.ok_or_else(|| BuildError::missing_field("locations"))?,
        })
    }
}
