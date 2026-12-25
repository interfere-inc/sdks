pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItem {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub line: i64,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItemBuilder {
    path: Option<String>,
    line: Option<i64>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItemBuilder {
    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn line(mut self, value: i64) -> Self {
        self.line = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`path`](WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItemBuilder::path)
    /// - [`line`](WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItemBuilder::line)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviewsInlineLocationsItem {
            path: self.path.ok_or_else(|| BuildError::missing_field("path"))?,
            line: self.line.ok_or_else(|| BuildError::missing_field("line"))?,
        })
    }
}
