pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct TimelineEventContentTwelveCauseOpenFailuresItem {
    #[serde(rename = "traceId")]
    #[serde(default)]
    pub trace_id: String,
}

impl TimelineEventContentTwelveCauseOpenFailuresItem {
    pub fn builder() -> TimelineEventContentTwelveCauseOpenFailuresItemBuilder {
        <TimelineEventContentTwelveCauseOpenFailuresItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentTwelveCauseOpenFailuresItemBuilder {
    trace_id: Option<String>,
}

impl TimelineEventContentTwelveCauseOpenFailuresItemBuilder {
    pub fn trace_id(mut self, value: impl Into<String>) -> Self {
        self.trace_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentTwelveCauseOpenFailuresItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`trace_id`](TimelineEventContentTwelveCauseOpenFailuresItemBuilder::trace_id)
    pub fn build(self) -> Result<TimelineEventContentTwelveCauseOpenFailuresItem, BuildError> {
        Ok(TimelineEventContentTwelveCauseOpenFailuresItem {
            trace_id: self.trace_id.ok_or_else(|| BuildError::missing_field("trace_id"))?,
        })
    }
}
