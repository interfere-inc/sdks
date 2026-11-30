pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest {
    pub kind: ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestKind,
    #[serde(rename = "sessionId")]
    #[serde(default)]
    pub session_id: String,
    #[serde(rename = "windowId")]
    #[serde(default)]
    pub window_id: String,
    #[serde(default)]
    pub timestamps: Vec<i64>,
    #[serde(rename = "eventsDigest")]
    #[serde(default)]
    pub events_digest: String,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest {
    pub fn builder() -> ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder {
        <ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder {
    kind: Option<ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestKind>,
    session_id: Option<String>,
    window_id: Option<String>,
    timestamps: Option<Vec<i64>>,
    events_digest: Option<String>,
}

impl ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder {
    pub fn kind(mut self, value: ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn session_id(mut self, value: impl Into<String>) -> Self {
        self.session_id = Some(value.into());
        self
    }

    pub fn window_id(mut self, value: impl Into<String>) -> Self {
        self.window_id = Some(value.into());
        self
    }

    pub fn timestamps(mut self, value: Vec<i64>) -> Self {
        self.timestamps = Some(value);
        self
    }

    pub fn events_digest(mut self, value: impl Into<String>) -> Self {
        self.events_digest = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder::kind)
    /// - [`session_id`](ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder::session_id)
    /// - [`window_id`](ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder::window_id)
    /// - [`timestamps`](ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder::timestamps)
    /// - [`events_digest`](ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigestBuilder::events_digest)
    pub fn build(self) -> Result<ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest, BuildError> {
        Ok(ProblemEvidenceResponseObservationsItemEvidenceItemEventsDigest {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            session_id: self.session_id.ok_or_else(|| BuildError::missing_field("session_id"))?,
            window_id: self.window_id.ok_or_else(|| BuildError::missing_field("window_id"))?,
            timestamps: self.timestamps.ok_or_else(|| BuildError::missing_field("timestamps"))?,
            events_digest: self.events_digest.ok_or_else(|| BuildError::missing_field("events_digest"))?,
        })
    }
}
