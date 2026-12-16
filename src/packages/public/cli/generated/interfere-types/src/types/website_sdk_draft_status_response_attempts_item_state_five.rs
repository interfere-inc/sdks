pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateFive {
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateFiveStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateFive {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateFiveBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateFiveBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateFiveBuilder {
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateFiveStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateFiveBuilder {
    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateFiveStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateFive`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateFiveBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateFive, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateFive {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
