pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItem {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub line: i64,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItemBuilder {
    path: Option<String>,
    line: Option<i64>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn line(mut self, value: i64) -> Self {
        self.line = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItemBuilder::path)
    /// - [`line`](WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItemBuilder::line)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviewsInlineLocationsItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            line: self.line.ok_or_else(|| BuildError::missing_field("line"))?,
        })
    }
}
