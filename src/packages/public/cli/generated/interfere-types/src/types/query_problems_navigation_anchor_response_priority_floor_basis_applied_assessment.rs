pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessment {
    /// Whether affected users could see the failure, as session replays or the user's own report show it: visible when the page showed an error, a broken control or missing content; not-visible when replays show the user's screen and flow carrying on normally; unknown when no replay or report shows the user's screen.
    #[serde(rename = "userVisible")]
    pub user_visible: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentUserVisible,
    /// The business-critical flow the failure breaks: money for payment, checkout, billing or invoicing actions; auth for sign-in, sign-up or session access; data-loss when user data is lost or corrupted; none otherwise, including a failure on such a page that leaves its action working.
    #[serde(rename = "criticalPath")]
    pub critical_path: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentCriticalPath,
    /// Whether affected users got past the failure within the session: recovered when a retry, reload or automatic refetch succeeded and the user carried on; not-recovered when the user stayed blocked or left; unknown when the evidence does not show what happened next.
    #[serde(rename = "userRecovery")]
    pub user_recovery: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentUserRecovery,
    #[serde(rename = "agentPriority")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_priority: Option<QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentAgentPriority>,
}

impl QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessment {
    pub fn builder() -> QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentBuilder {
        <QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentBuilder {
    user_visible: Option<QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentUserVisible>,
    critical_path: Option<QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentCriticalPath>,
    user_recovery: Option<QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentUserRecovery>,
    agent_priority: Option<QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentAgentPriority>,
}

impl QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentBuilder {
    pub fn user_visible(mut self, value: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentUserVisible) -> Self {
        self.user_visible = Some(value);
        self
    }

    pub fn critical_path(mut self, value: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentCriticalPath) -> Self {
        self.critical_path = Some(value);
        self
    }

    pub fn user_recovery(mut self, value: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentUserRecovery) -> Self {
        self.user_recovery = Some(value);
        self
    }

    pub fn agent_priority(mut self, value: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentAgentPriority) -> Self {
        self.agent_priority = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessment`].
    /// This method will fail if any of the following fields are not set:
    /// - [`user_visible`](QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentBuilder::user_visible)
    /// - [`critical_path`](QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentBuilder::critical_path)
    /// - [`user_recovery`](QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessmentBuilder::user_recovery)
    pub fn build(self) -> Result<QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessment, BuildError> {
        Ok(QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedAssessment {
            user_visible: self.user_visible.ok_or_else(|| BuildError::missing_field("user_visible"))?,
            critical_path: self.critical_path.ok_or_else(|| BuildError::missing_field("critical_path"))?,
            user_recovery: self.user_recovery.ok_or_else(|| BuildError::missing_field("user_recovery"))?,
            agent_priority: self.agent_priority,
        })
    }
}
