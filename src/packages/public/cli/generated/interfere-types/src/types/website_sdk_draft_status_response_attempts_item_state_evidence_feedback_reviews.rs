pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviews {
    #[serde(default)]
    pub approved: i64,
    #[serde(rename = "changesRequested")]
    #[serde(default)]
    pub changes_requested: i64,
    #[serde(default)]
    pub commented: i64,
    #[serde(rename = "inlineLocations")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_locations: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItem>>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviews {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsBuilder {
    approved: Option<i64>,
    changes_requested: Option<i64>,
    commented: Option<i64>,
    inline_locations: Option<Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItem>>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsBuilder {
    pub fn approved(mut self, value: i64) -> Self {
        self.approved = Some(value);
        self
    }

    pub fn changes_requested(mut self, value: i64) -> Self {
        self.changes_requested = Some(value);
        self
    }

    pub fn commented(mut self, value: i64) -> Self {
        self.commented = Some(value);
        self
    }

    pub fn inline_locations(mut self, value: Vec<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsInlineLocationsItem>) -> Self {
        self.inline_locations = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviews`].
    /// This method will fail if any of the following fields are not set:
    /// - [`approved`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsBuilder::approved)
    /// - [`changes_requested`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsBuilder::changes_requested)
    /// - [`commented`](WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviewsBuilder::commented)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviews, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateEvidenceFeedbackReviews {
            approved: self.approved.ok_or_else(|| BuildError::missing_field("approved"))?,
            changes_requested: self.changes_requested.ok_or_else(|| BuildError::missing_field("changes_requested"))?,
            commented: self.commented.ok_or_else(|| BuildError::missing_field("commented"))?,
            inline_locations: self.inline_locations,
        })
    }
}
