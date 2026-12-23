pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedback {
    #[serde(rename = "headSha")]
    #[serde(default)]
    pub head_sha: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviews: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviews>,
    #[serde(rename = "generatedHeadReviews")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_head_reviews: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviews>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedback {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackBuilder {
    head_sha: Option<String>,
    reviews: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviews>,
    generated_head_reviews: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviews>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackBuilder {
    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    pub fn reviews(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackReviews) -> Self {
        self.reviews = Some(value);
        self
    }

    pub fn generated_head_reviews(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackGeneratedHeadReviews) -> Self {
        self.generated_head_reviews = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedback`].
    /// This method will fail if any of the following fields are not set:
    /// - [`head_sha`](WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedbackBuilder::head_sha)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedback, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateBaseDriftFeedback {
            head_sha: self.head_sha.ok_or_else(|| BuildError::missing_field("head_sha"))?,
            reviews: self.reviews,
            generated_head_reviews: self.generated_head_reviews,
        })
    }
}
