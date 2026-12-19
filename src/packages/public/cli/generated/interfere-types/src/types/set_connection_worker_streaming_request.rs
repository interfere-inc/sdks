pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetConnectionWorkerStreamingRequest {
    #[serde(default)]
    pub workers: Vec<String>,
    #[serde(default)]
    pub streaming: bool,
}

impl SetConnectionWorkerStreamingRequest {
    pub fn builder() -> SetConnectionWorkerStreamingRequestBuilder {
        <SetConnectionWorkerStreamingRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetConnectionWorkerStreamingRequestBuilder {
    workers: Option<Vec<String>>,
    streaming: Option<bool>,
}

impl SetConnectionWorkerStreamingRequestBuilder {
    pub fn workers(mut self, value: Vec<String>) -> Self {
        self.workers = Some(value);
        self
    }

    pub fn streaming(mut self, value: bool) -> Self {
        self.streaming = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetConnectionWorkerStreamingRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workers`](SetConnectionWorkerStreamingRequestBuilder::workers)
    /// - [`streaming`](SetConnectionWorkerStreamingRequestBuilder::streaming)
    pub fn build(self) -> Result<SetConnectionWorkerStreamingRequest, BuildError> {
        Ok(SetConnectionWorkerStreamingRequest {
            workers: self.workers.ok_or_else(|| BuildError::missing_field("workers"))?,
            streaming: self.streaming.ok_or_else(|| BuildError::missing_field("streaming"))?,
        })
    }
}

