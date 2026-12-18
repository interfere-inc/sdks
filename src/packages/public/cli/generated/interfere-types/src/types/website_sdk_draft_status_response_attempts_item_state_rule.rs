pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateRule {
    pub reason: WebsiteSdkDraftStatusResponseAttemptsItemStateRuleReason,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<String>,
    pub status: WebsiteSdkDraftStatusResponseAttemptsItemStateRuleStatus,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub step: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateRule {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemStateRuleBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemStateRuleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemStateRuleBuilder {
    reason: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateRuleReason>,
    rule: Option<String>,
    status: Option<WebsiteSdkDraftStatusResponseAttemptsItemStateRuleStatus>,
    step: Option<String>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemStateRuleBuilder {
    pub fn reason(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateRuleReason) -> Self {
        self.reason = Some(value);
        self
    }

    pub fn rule(mut self, value: impl Into<String>) -> Self {
        self.rule = Some(value.into());
        self
    }

    pub fn status(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemStateRuleStatus) -> Self {
        self.status = Some(value);
        self
    }

    pub fn step(mut self, value: impl Into<String>) -> Self {
        self.step = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemStateRule`].
    /// This method will fail if any of the following fields are not set:
    /// - [`reason`](WebsiteSdkDraftStatusResponseAttemptsItemStateRuleBuilder::reason)
    /// - [`status`](WebsiteSdkDraftStatusResponseAttemptsItemStateRuleBuilder::status)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemStateRule, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemStateRule {
            reason: self.reason.ok_or_else(|| BuildError::missing_field("reason"))?,
            rule: self.rule,
            status: self.status.ok_or_else(|| BuildError::missing_field("status"))?,
            step: self.step,
        })
    }
}
