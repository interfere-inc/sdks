pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryMembershipRequestsForUserResponseItemOrganization {
    #[serde(rename = "allowMemberWorkspaceCreation")]
    #[serde(default)]
    pub allow_member_workspace_creation: bool,
    #[serde(rename = "autoAssignProblems")]
    #[serde(default)]
    pub auto_assign_problems: bool,
    #[serde(rename = "autoCreatePrs")]
    #[serde(default)]
    pub auto_create_prs: bool,
    #[serde(rename = "codeGenerationConnectionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_generation_connection_id: Option<String>,
    #[serde(rename = "clerkOrgId")]
    #[serde(default)]
    pub clerk_org_id: String,
    #[serde(rename = "clerkUpdatedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub clerk_updated_at: Option<f64>,
    #[serde(rename = "dataResidencyLocation")]
    pub data_residency_location: QueryMembershipRequestsForUserResponseItemOrganizationDataResidencyLocation,
    #[serde(rename = "defaultWebsiteSettings")]
    pub default_website_settings: QueryMembershipRequestsForUserResponseItemOrganizationDefaultWebsiteSettings,
    #[serde(rename = "demoResetAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub demo_reset_at: Option<f64>,
    #[serde(rename = "demoResetStatus")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub demo_reset_status: Option<QueryMembershipRequestsForUserResponseItemOrganizationDemoResetStatus>,
    #[serde(rename = "demoWorkspace")]
    #[serde(default)]
    pub demo_workspace: bool,
    #[serde(rename = "enabledAuthMethods")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enabled_auth_methods: Option<Vec<QueryMembershipRequestsForUserResponseItemOrganizationEnabledAuthMethodsItem>>,
    #[serde(rename = "environmentFiltering")]
    #[serde(default)]
    pub environment_filtering: bool,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "requireSignedIdentities")]
    #[serde(default)]
    pub require_signed_identities: bool,
    #[serde(rename = "imageUrl")]
    #[serde(default)]
    pub image_url: String,
    #[serde(rename = "impersonationExpiresAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub impersonation_expires_at: Option<f64>,
    #[serde(rename = "impersonationGranted")]
    #[serde(default)]
    pub impersonation_granted: bool,
    #[serde(rename = "interceptAgreementId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intercept_agreement_id: Option<String>,
    #[serde(rename = "interceptEnabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intercept_enabled: Option<bool>,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "onboardingCompletedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub onboarding_completed_at: Option<f64>,
    #[serde(rename = "planTier")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan_tier: Option<QueryMembershipRequestsForUserResponseItemOrganizationPlanTier>,
    #[serde(rename = "residencyPolicy")]
    pub residency_policy: QueryMembershipRequestsForUserResponseItemOrganizationResidencyPolicy,
    #[serde(default)]
    pub slug: String,
    #[serde(rename = "stripeCustomerId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stripe_customer_id: Option<String>,
    #[serde(rename = "createdAt")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub created_at: f64,
    #[serde(rename = "deletedAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub deleted_at: Option<f64>,
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub updated_at: f64,
}

impl QueryMembershipRequestsForUserResponseItemOrganization {
    pub fn builder() -> QueryMembershipRequestsForUserResponseItemOrganizationBuilder {
        <QueryMembershipRequestsForUserResponseItemOrganizationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryMembershipRequestsForUserResponseItemOrganizationBuilder {
    allow_member_workspace_creation: Option<bool>,
    auto_assign_problems: Option<bool>,
    auto_create_prs: Option<bool>,
    code_generation_connection_id: Option<String>,
    clerk_org_id: Option<String>,
    clerk_updated_at: Option<f64>,
    data_residency_location: Option<QueryMembershipRequestsForUserResponseItemOrganizationDataResidencyLocation>,
    default_website_settings: Option<QueryMembershipRequestsForUserResponseItemOrganizationDefaultWebsiteSettings>,
    demo_reset_at: Option<f64>,
    demo_reset_status: Option<QueryMembershipRequestsForUserResponseItemOrganizationDemoResetStatus>,
    demo_workspace: Option<bool>,
    enabled_auth_methods: Option<Vec<QueryMembershipRequestsForUserResponseItemOrganizationEnabledAuthMethodsItem>>,
    environment_filtering: Option<bool>,
    id: Option<String>,
    require_signed_identities: Option<bool>,
    image_url: Option<String>,
    impersonation_expires_at: Option<f64>,
    impersonation_granted: Option<bool>,
    intercept_agreement_id: Option<String>,
    intercept_enabled: Option<bool>,
    name: Option<String>,
    onboarding_completed_at: Option<f64>,
    plan_tier: Option<QueryMembershipRequestsForUserResponseItemOrganizationPlanTier>,
    residency_policy: Option<QueryMembershipRequestsForUserResponseItemOrganizationResidencyPolicy>,
    slug: Option<String>,
    stripe_customer_id: Option<String>,
    created_at: Option<f64>,
    deleted_at: Option<f64>,
    updated_at: Option<f64>,
}

impl QueryMembershipRequestsForUserResponseItemOrganizationBuilder {
    pub fn allow_member_workspace_creation(mut self, value: bool) -> Self {
        self.allow_member_workspace_creation = Some(value);
        self
    }

    pub fn auto_assign_problems(mut self, value: bool) -> Self {
        self.auto_assign_problems = Some(value);
        self
    }

    pub fn auto_create_prs(mut self, value: bool) -> Self {
        self.auto_create_prs = Some(value);
        self
    }

    pub fn code_generation_connection_id(mut self, value: impl Into<String>) -> Self {
        self.code_generation_connection_id = Some(value.into());
        self
    }

    pub fn clerk_org_id(mut self, value: impl Into<String>) -> Self {
        self.clerk_org_id = Some(value.into());
        self
    }

    pub fn clerk_updated_at(mut self, value: f64) -> Self {
        self.clerk_updated_at = Some(value);
        self
    }

    pub fn data_residency_location(mut self, value: QueryMembershipRequestsForUserResponseItemOrganizationDataResidencyLocation) -> Self {
        self.data_residency_location = Some(value);
        self
    }

    pub fn default_website_settings(mut self, value: QueryMembershipRequestsForUserResponseItemOrganizationDefaultWebsiteSettings) -> Self {
        self.default_website_settings = Some(value);
        self
    }

    pub fn demo_reset_at(mut self, value: f64) -> Self {
        self.demo_reset_at = Some(value);
        self
    }

    pub fn demo_reset_status(mut self, value: QueryMembershipRequestsForUserResponseItemOrganizationDemoResetStatus) -> Self {
        self.demo_reset_status = Some(value);
        self
    }

    pub fn demo_workspace(mut self, value: bool) -> Self {
        self.demo_workspace = Some(value);
        self
    }

    pub fn enabled_auth_methods(mut self, value: Vec<QueryMembershipRequestsForUserResponseItemOrganizationEnabledAuthMethodsItem>) -> Self {
        self.enabled_auth_methods = Some(value);
        self
    }

    pub fn environment_filtering(mut self, value: bool) -> Self {
        self.environment_filtering = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn require_signed_identities(mut self, value: bool) -> Self {
        self.require_signed_identities = Some(value);
        self
    }

    pub fn image_url(mut self, value: impl Into<String>) -> Self {
        self.image_url = Some(value.into());
        self
    }

    pub fn impersonation_expires_at(mut self, value: f64) -> Self {
        self.impersonation_expires_at = Some(value);
        self
    }

    pub fn impersonation_granted(mut self, value: bool) -> Self {
        self.impersonation_granted = Some(value);
        self
    }

    pub fn intercept_agreement_id(mut self, value: impl Into<String>) -> Self {
        self.intercept_agreement_id = Some(value.into());
        self
    }

    pub fn intercept_enabled(mut self, value: bool) -> Self {
        self.intercept_enabled = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn onboarding_completed_at(mut self, value: f64) -> Self {
        self.onboarding_completed_at = Some(value);
        self
    }

    pub fn plan_tier(mut self, value: QueryMembershipRequestsForUserResponseItemOrganizationPlanTier) -> Self {
        self.plan_tier = Some(value);
        self
    }

    pub fn residency_policy(mut self, value: QueryMembershipRequestsForUserResponseItemOrganizationResidencyPolicy) -> Self {
        self.residency_policy = Some(value);
        self
    }

    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }

    pub fn stripe_customer_id(mut self, value: impl Into<String>) -> Self {
        self.stripe_customer_id = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: f64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn deleted_at(mut self, value: f64) -> Self {
        self.deleted_at = Some(value);
        self
    }

    pub fn updated_at(mut self, value: f64) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryMembershipRequestsForUserResponseItemOrganization`].
    /// This method will fail if any of the following fields are not set:
    /// - [`allow_member_workspace_creation`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::allow_member_workspace_creation)
    /// - [`auto_assign_problems`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::auto_assign_problems)
    /// - [`auto_create_prs`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::auto_create_prs)
    /// - [`clerk_org_id`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::clerk_org_id)
    /// - [`data_residency_location`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::data_residency_location)
    /// - [`default_website_settings`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::default_website_settings)
    /// - [`demo_workspace`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::demo_workspace)
    /// - [`environment_filtering`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::environment_filtering)
    /// - [`id`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::id)
    /// - [`require_signed_identities`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::require_signed_identities)
    /// - [`image_url`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::image_url)
    /// - [`impersonation_granted`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::impersonation_granted)
    /// - [`name`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::name)
    /// - [`residency_policy`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::residency_policy)
    /// - [`slug`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::slug)
    /// - [`created_at`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::created_at)
    /// - [`updated_at`](QueryMembershipRequestsForUserResponseItemOrganizationBuilder::updated_at)
    pub fn build(self) -> Result<QueryMembershipRequestsForUserResponseItemOrganization, BuildError> {
        Ok(QueryMembershipRequestsForUserResponseItemOrganization {
            allow_member_workspace_creation: self.allow_member_workspace_creation.ok_or_else(|| BuildError::missing_field("allow_member_workspace_creation"))?,
            auto_assign_problems: self.auto_assign_problems.ok_or_else(|| BuildError::missing_field("auto_assign_problems"))?,
            auto_create_prs: self.auto_create_prs.ok_or_else(|| BuildError::missing_field("auto_create_prs"))?,
            code_generation_connection_id: self.code_generation_connection_id,
            clerk_org_id: self.clerk_org_id.ok_or_else(|| BuildError::missing_field("clerk_org_id"))?,
            clerk_updated_at: self.clerk_updated_at,
            data_residency_location: self.data_residency_location.ok_or_else(|| BuildError::missing_field("data_residency_location"))?,
            default_website_settings: self.default_website_settings.ok_or_else(|| BuildError::missing_field("default_website_settings"))?,
            demo_reset_at: self.demo_reset_at,
            demo_reset_status: self.demo_reset_status,
            demo_workspace: self.demo_workspace.ok_or_else(|| BuildError::missing_field("demo_workspace"))?,
            enabled_auth_methods: self.enabled_auth_methods,
            environment_filtering: self.environment_filtering.ok_or_else(|| BuildError::missing_field("environment_filtering"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            require_signed_identities: self.require_signed_identities.ok_or_else(|| BuildError::missing_field("require_signed_identities"))?,
            image_url: self.image_url.ok_or_else(|| BuildError::missing_field("image_url"))?,
            impersonation_expires_at: self.impersonation_expires_at,
            impersonation_granted: self.impersonation_granted.ok_or_else(|| BuildError::missing_field("impersonation_granted"))?,
            intercept_agreement_id: self.intercept_agreement_id,
            intercept_enabled: self.intercept_enabled,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            onboarding_completed_at: self.onboarding_completed_at,
            plan_tier: self.plan_tier,
            residency_policy: self.residency_policy.ok_or_else(|| BuildError::missing_field("residency_policy"))?,
            slug: self.slug.ok_or_else(|| BuildError::missing_field("slug"))?,
            stripe_customer_id: self.stripe_customer_id,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            deleted_at: self.deleted_at,
            updated_at: self.updated_at.ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
