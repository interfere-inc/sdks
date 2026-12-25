pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItem {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub line: i64,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItemBuilder {
    path: Option<String>,
    line: Option<i64>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn line(mut self, value: i64) -> Self {
        self.line = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItemBuilder::path)
    /// - [`line`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItemBuilder::line)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            line: self.line.ok_or_else(|| BuildError::missing_field("line"))?,
        })
    }
}
