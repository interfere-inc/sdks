pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetConnectionWorkerStreamingResponse {
    #[serde(default)]
    pub workers: Vec<SetConnectionWorkerStreamingResponseWorkersItem>,
}

impl SetConnectionWorkerStreamingResponse {
    pub fn builder() -> SetConnectionWorkerStreamingResponseBuilder {
        <SetConnectionWorkerStreamingResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetConnectionWorkerStreamingResponseBuilder {
    workers: Option<Vec<SetConnectionWorkerStreamingResponseWorkersItem>>,
}

impl SetConnectionWorkerStreamingResponseBuilder {
    pub fn workers(mut self, value: Vec<SetConnectionWorkerStreamingResponseWorkersItem>) -> Self {
        self.workers = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetConnectionWorkerStreamingResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`workers`](SetConnectionWorkerStreamingResponseBuilder::workers)
    pub fn build(self) -> Result<SetConnectionWorkerStreamingResponse, BuildError> {
        Ok(SetConnectionWorkerStreamingResponse {
            workers: self.workers.ok_or_else(|| BuildError::missing_field("workers"))?,
        })
    }
}
