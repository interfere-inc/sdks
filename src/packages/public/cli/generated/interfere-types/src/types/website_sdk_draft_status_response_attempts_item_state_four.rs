pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateFour {
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateFourStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateFour {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateFourBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateFourBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateFourBuilder {
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateFourStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateFourBuilder {
    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateFourStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateFour`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateFourBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateFour, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateFour {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
