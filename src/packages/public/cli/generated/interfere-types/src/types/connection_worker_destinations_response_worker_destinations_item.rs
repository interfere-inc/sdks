pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConnectionWorkerDestinationsResponseWorkerDestinationsItem {
    #[serde(default)]
    pub worker: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
}

impl ConnectionWorkerDestinationsResponseWorkerDestinationsItem {
    pub fn builder() -> ConnectionWorkerDestinationsResponseWorkerDestinationsItemBuilder {
        <ConnectionWorkerDestinationsResponseWorkerDestinationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionWorkerDestinationsResponseWorkerDestinationsItemBuilder {
    worker: Option<String>,
    trace: Option<String>,
    log: Option<String>,
}

impl ConnectionWorkerDestinationsResponseWorkerDestinationsItemBuilder {
    pub fn worker(mut self, value: impl Into<String>) -> Self {
        self.worker = Some(value.into());
        self
    }

    pub fn trace(mut self, value: impl Into<String>) -> Self {
        self.trace = Some(value.into());
        self
    }

    pub fn log(mut self, value: impl Into<String>) -> Self {
        self.log = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ConnectionWorkerDestinationsResponseWorkerDestinationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`worker`](ConnectionWorkerDestinationsResponseWorkerDestinationsItemBuilder::worker)
    pub fn build(self) -> Result<ConnectionWorkerDestinationsResponseWorkerDestinationsItem, BuildError> {
        Ok(ConnectionWorkerDestinationsResponseWorkerDestinationsItem {
            worker: self.worker.ok_or_else(|| BuildError::missing_field("worker"))?,
            trace: self.trace,
            log: self.log,
        })
    }
}
