pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SetWorkflowChannelSettingsRequestArgsWorkflowKeysItem {
    CollabProblemAssigned,
    CollabMention,
    CollabReaction,
    LifecycleFirstProblem,
    LifecycleFirstResolved,
    LifecycleNoGithub,
    LifecycleNoSdkEvents,
    LifecycleTrialConverted,
    LifecycleWelcome,
    ProblemNeedsAttention,
    ProblemReopened,
    ProblemRouting,
    ProblemsDigest,
    ProblemsOpened,
    SubscriptionsComment,
    TeamMembershipRequest,
    WorkspaceBilling,
    WorkspaceIntegrationStatus,
    WorkspacePickSlackChannel,
    WorkspacePickSlackChannelFollowup,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for SetWorkflowChannelSettingsRequestArgsWorkflowKeysItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CollabProblemAssigned => serializer.serialize_str("collab-problem-assigned"),
            Self::CollabMention => serializer.serialize_str("collab-mention"),
            Self::CollabReaction => serializer.serialize_str("collab-reaction"),
            Self::LifecycleFirstProblem => serializer.serialize_str("lifecycle-first-problem"),
            Self::LifecycleFirstResolved => serializer.serialize_str("lifecycle-first-resolved"),
            Self::LifecycleNoGithub => serializer.serialize_str("lifecycle-no-github"),
            Self::LifecycleNoSdkEvents => serializer.serialize_str("lifecycle-no-sdk-events"),
            Self::LifecycleTrialConverted => serializer.serialize_str("lifecycle-trial-converted"),
            Self::LifecycleWelcome => serializer.serialize_str("lifecycle-welcome"),
            Self::ProblemNeedsAttention => serializer.serialize_str("problem-needs-attention"),
            Self::ProblemReopened => serializer.serialize_str("problem-reopened"),
            Self::ProblemRouting => serializer.serialize_str("problem-routing"),
            Self::ProblemsDigest => serializer.serialize_str("problems-digest"),
            Self::ProblemsOpened => serializer.serialize_str("problems-opened"),
            Self::SubscriptionsComment => serializer.serialize_str("subscriptions-comment"),
            Self::TeamMembershipRequest => serializer.serialize_str("team-membership-request"),
            Self::WorkspaceBilling => serializer.serialize_str("workspace-billing"),
            Self::WorkspaceIntegrationStatus => serializer.serialize_str("workspace-integration-status"),
            Self::WorkspacePickSlackChannel => serializer.serialize_str("workspace-pick-slack-channel"),
            Self::WorkspacePickSlackChannelFollowup => serializer.serialize_str("workspace-pick-slack-channel-followup"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for SetWorkflowChannelSettingsRequestArgsWorkflowKeysItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "collab-problem-assigned" => Ok(Self::CollabProblemAssigned),
            "collab-mention" => Ok(Self::CollabMention),
            "collab-reaction" => Ok(Self::CollabReaction),
            "lifecycle-first-problem" => Ok(Self::LifecycleFirstProblem),
            "lifecycle-first-resolved" => Ok(Self::LifecycleFirstResolved),
            "lifecycle-no-github" => Ok(Self::LifecycleNoGithub),
            "lifecycle-no-sdk-events" => Ok(Self::LifecycleNoSdkEvents),
            "lifecycle-trial-converted" => Ok(Self::LifecycleTrialConverted),
            "lifecycle-welcome" => Ok(Self::LifecycleWelcome),
            "problem-needs-attention" => Ok(Self::ProblemNeedsAttention),
            "problem-reopened" => Ok(Self::ProblemReopened),
            "problem-routing" => Ok(Self::ProblemRouting),
            "problems-digest" => Ok(Self::ProblemsDigest),
            "problems-opened" => Ok(Self::ProblemsOpened),
            "subscriptions-comment" => Ok(Self::SubscriptionsComment),
            "team-membership-request" => Ok(Self::TeamMembershipRequest),
            "workspace-billing" => Ok(Self::WorkspaceBilling),
            "workspace-integration-status" => Ok(Self::WorkspaceIntegrationStatus),
            "workspace-pick-slack-channel" => Ok(Self::WorkspacePickSlackChannel),
            "workspace-pick-slack-channel-followup" => Ok(Self::WorkspacePickSlackChannelFollowup),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for SetWorkflowChannelSettingsRequestArgsWorkflowKeysItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CollabProblemAssigned => write!(f, "collab-problem-assigned"),
            Self::CollabMention => write!(f, "collab-mention"),
            Self::CollabReaction => write!(f, "collab-reaction"),
            Self::LifecycleFirstProblem => write!(f, "lifecycle-first-problem"),
            Self::LifecycleFirstResolved => write!(f, "lifecycle-first-resolved"),
            Self::LifecycleNoGithub => write!(f, "lifecycle-no-github"),
            Self::LifecycleNoSdkEvents => write!(f, "lifecycle-no-sdk-events"),
            Self::LifecycleTrialConverted => write!(f, "lifecycle-trial-converted"),
            Self::LifecycleWelcome => write!(f, "lifecycle-welcome"),
            Self::ProblemNeedsAttention => write!(f, "problem-needs-attention"),
            Self::ProblemReopened => write!(f, "problem-reopened"),
            Self::ProblemRouting => write!(f, "problem-routing"),
            Self::ProblemsDigest => write!(f, "problems-digest"),
            Self::ProblemsOpened => write!(f, "problems-opened"),
            Self::SubscriptionsComment => write!(f, "subscriptions-comment"),
            Self::TeamMembershipRequest => write!(f, "team-membership-request"),
            Self::WorkspaceBilling => write!(f, "workspace-billing"),
            Self::WorkspaceIntegrationStatus => write!(f, "workspace-integration-status"),
            Self::WorkspacePickSlackChannel => write!(f, "workspace-pick-slack-channel"),
            Self::WorkspacePickSlackChannelFollowup => write!(f, "workspace-pick-slack-channel-followup"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
