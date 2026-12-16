pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDrift {
    #[serde(rename = "observedBaseSha")]
    #[serde(default)]
    pub observed_base_sha: String,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDrift {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDriftBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDriftBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDriftBuilder {
    observed_base_sha: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDriftBuilder {
    pub fn observed_base_sha(mut self, value: impl Into<String>) -> Self {
        self.observed_base_sha = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDrift`].
    /// This method will fail if any of the following fields are not set:
    /// - [`observed_base_sha`](WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDriftBuilder::observed_base_sha)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDrift, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateUnfinishedBaseDrift {
            observed_base_sha: self.observed_base_sha.ok_or_else(|| BuildError::missing_field("observed_base_sha"))?,
        })
    }
}
