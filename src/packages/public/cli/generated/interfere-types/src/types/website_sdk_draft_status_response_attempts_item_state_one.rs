pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateOne {
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateOneStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateOne {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateOneBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateOneBuilder {
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateOneStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateOneBuilder {
    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateOneStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateOneBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateOne, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateOne {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
