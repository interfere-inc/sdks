pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedback {
    #[serde(rename = "headSha")]
    #[serde(default)]
    pub head_sha: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviews: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviews>,
    #[serde(rename = "generatedHeadReviews")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_head_reviews: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackGeneratedHeadReviews>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedback {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackBuilder {
    head_sha: Option<String>,
    reviews: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviews>,
    generated_head_reviews: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackGeneratedHeadReviews>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackBuilder {
    pub fn head_sha(mut self, value: impl Into<String>) -> Self {
        self.head_sha = Some(value.into());
        self
    }

    pub fn reviews(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviews) -> Self {
        self.reviews = Some(value);
        self
    }

    pub fn generated_head_reviews(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackGeneratedHeadReviews) -> Self {
        self.generated_head_reviews = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedback`].
    /// This method will fail if any of the following fields are not set:
    /// - [`head_sha`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackBuilder::head_sha)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedback, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedback {
            head_sha: self.head_sha.ok_or_else(|| BuildError::missing_field("head_sha"))?,
            reviews: self.reviews,
            generated_head_reviews: self.generated_head_reviews,
        })
    }
}
