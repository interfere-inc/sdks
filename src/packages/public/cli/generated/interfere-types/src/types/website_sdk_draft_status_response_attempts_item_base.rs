pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemBase {
    #[serde(default)]
    pub r#ref: String,
    #[serde(default)]
    pub sha: String,
    pub source: WebsiteSdkDraftStatusResponseAttemptsItemBaseSource,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemBase {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemBaseBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemBaseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemBaseBuilder {
    r#ref: Option<String>,
    sha: Option<String>,
    source: Option<WebsiteSdkDraftStatusResponseAttemptsItemBaseSource>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemBaseBuilder {
    pub fn r#ref(mut self, value: impl Into<String>) -> Self {
        self.r#ref = Some(value.into());
        self
    }

    pub fn sha(mut self, value: impl Into<String>) -> Self {
        self.sha = Some(value.into());
        self
    }

    pub fn source(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemBaseSource) -> Self {
        self.source = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemBase`].
    /// This method will fail if any of the following fields are not set:
    /// - [`r#ref`](WebsiteSdkDraftStatusResponseAttemptsItemBaseBuilder::r#ref)
    /// - [`sha`](WebsiteSdkDraftStatusResponseAttemptsItemBaseBuilder::sha)
    /// - [`source`](WebsiteSdkDraftStatusResponseAttemptsItemBaseBuilder::source)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemBase, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemBase {
            r#ref: self.r#ref.ok_or_else(|| BuildError::missing_field("r#ref"))?,
            sha: self.sha.ok_or_else(|| BuildError::missing_field("sha"))?,
            source: self.source.ok_or_else(|| BuildError::missing_field("source"))?,
        })
    }
}
