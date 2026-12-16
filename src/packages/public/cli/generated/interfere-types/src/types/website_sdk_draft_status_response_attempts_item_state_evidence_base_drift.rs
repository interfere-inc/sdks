pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDrift {
    #[serde(rename = "observedBaseSha")]
    #[serde(default)]
    pub observed_base_sha: String,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDrift {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDriftBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDriftBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDriftBuilder {
    observed_base_sha: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDriftBuilder {
    pub fn observed_base_sha(mut self, value: impl Into<String>) -> Self {
        self.observed_base_sha = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDrift`].
    /// This method will fail if any of the following fields are not set:
    /// - [`observed_base_sha`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDriftBuilder::observed_base_sha)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDrift, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceBaseDrift {
            observed_base_sha: self.observed_base_sha.ok_or_else(|| BuildError::missing_field("observed_base_sha"))?,
        })
    }
}
