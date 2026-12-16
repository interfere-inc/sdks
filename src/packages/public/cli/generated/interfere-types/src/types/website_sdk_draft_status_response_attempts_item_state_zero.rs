pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateZero {
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateZeroStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateZero {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateZeroBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateZeroBuilder {
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateZeroStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateZeroBuilder {
    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateZeroStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateZeroBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateZero, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateZero {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
