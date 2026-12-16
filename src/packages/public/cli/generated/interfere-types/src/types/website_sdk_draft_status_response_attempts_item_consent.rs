pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemConsent {
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "confirmedAt")]
    #[serde(default)]
    pub confirmed_at: i64,
    #[serde(rename = "confirmedBy")]
    #[serde(default)]
    pub confirmed_by: String,
    pub version: WebsiteSdkDraftStatusResponseAttemptsItemConsentVersion,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemConsent {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemConsentBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemConsentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemConsentBuilder {
    confirmed_at: Option<i64>,
    confirmed_by: Option<String>,
    version: Option<WebsiteSdkDraftStatusResponseAttemptsItemConsentVersion>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemConsentBuilder {
    pub fn confirmed_at(mut self, value: i64) -> Self {
        self.confirmed_at = Some(value);
        self
    }

    pub fn confirmed_by(mut self, value: impl Into<String>) -> Self {
        self.confirmed_by = Some(value.into());
        self
    }

    pub fn version(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemConsentVersion) -> Self {
        self.version = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemConsent`].
    /// This method will fail if any of the following fields are not set:
    /// - [`confirmed_at`](WebsiteSdkDraftStatusResponseAttemptsItemConsentBuilder::confirmed_at)
    /// - [`confirmed_by`](WebsiteSdkDraftStatusResponseAttemptsItemConsentBuilder::confirmed_by)
    /// - [`version`](WebsiteSdkDraftStatusResponseAttemptsItemConsentBuilder::version)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemConsent, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemConsent {
            confirmed_at: self.confirmed_at.ok_or_else(|| BuildError::missing_field("confirmed_at"))?,
            confirmed_by: self.confirmed_by.ok_or_else(|| BuildError::missing_field("confirmed_by"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
