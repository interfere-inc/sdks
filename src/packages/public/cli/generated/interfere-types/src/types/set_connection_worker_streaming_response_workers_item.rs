pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetConnectionWorkerStreamingResponseWorkersItem {
    #[serde(default)]
    pub worker: String,
    #[serde(default)]
    pub streaming: bool,
}

impl SetConnectionWorkerStreamingResponseWorkersItem {
    pub fn builder() -> SetConnectionWorkerStreamingResponseWorkersItemBuilder {
        <SetConnectionWorkerStreamingResponseWorkersItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetConnectionWorkerStreamingResponseWorkersItemBuilder {
    worker: Option<String>,
    streaming: Option<bool>,
}

impl SetConnectionWorkerStreamingResponseWorkersItemBuilder {
    pub fn worker(mut self, value: impl Into<String>) -> Self {
        self.worker = Some(value.into());
        self
    }

    pub fn streaming(mut self, value: bool) -> Self {
        self.streaming = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetConnectionWorkerStreamingResponseWorkersItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`worker`](SetConnectionWorkerStreamingResponseWorkersItemBuilder::worker)
    /// - [`streaming`](SetConnectionWorkerStreamingResponseWorkersItemBuilder::streaming)
    pub fn build(self) -> Result<SetConnectionWorkerStreamingResponseWorkersItem, BuildError> {
        Ok(SetConnectionWorkerStreamingResponseWorkersItem {
            worker: self.worker.ok_or_else(|| BuildError::missing_field("worker"))?,
            streaming: self.streaming.ok_or_else(|| BuildError::missing_field("streaming"))?,
        })
    }
}
