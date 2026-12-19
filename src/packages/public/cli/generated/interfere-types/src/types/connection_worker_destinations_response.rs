pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ConnectionWorkerDestinationsResponse {
    #[serde(rename = "workerDestinations")]
    #[serde(default)]
    pub worker_destinations: Vec<ConnectionWorkerDestinationsResponseWorkerDestinationsItem>,
}

impl ConnectionWorkerDestinationsResponse {
    pub fn builder() -> ConnectionWorkerDestinationsResponseBuilder {
        <ConnectionWorkerDestinationsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ConnectionWorkerDestinationsResponseBuilder {
    worker_destinations: Option<Vec<ConnectionWorkerDestinationsResponseWorkerDestinationsItem>>,
}

impl ConnectionWorkerDestinationsResponseBuilder {
    pub fn worker_destinations(mut self, value: Vec<ConnectionWorkerDestinationsResponseWorkerDestinationsItem>) -> Self {
        self.worker_destinations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ConnectionWorkerDestinationsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`worker_destinations`](ConnectionWorkerDestinationsResponseBuilder::worker_destinations)
    pub fn build(self) -> Result<ConnectionWorkerDestinationsResponse, BuildError> {
        Ok(ConnectionWorkerDestinationsResponse {
            worker_destinations: self.worker_destinations.ok_or_else(|| BuildError::missing_field("worker_destinations"))?,
        })
    }
}
