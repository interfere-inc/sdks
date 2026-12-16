pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateThree {
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateThreeStatus,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateThree {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateThreeBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateThreeBuilder {
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateThreeStatus>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateThreeBuilder {
    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateThreeStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateThreeBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateThree, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateThree {
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
