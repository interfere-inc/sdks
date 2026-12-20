pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItem {
    pub base: WebsiteSdkDraftStatusResponseAttemptsItemBase,
    pub consent: WebsiteSdkDraftStatusResponseAttemptsItemConsent,
    #[serde(rename = "contractVersion")]
    #[serde(default)]
    pub contract_version: String,
    #[serde(rename = "codeGenerationConnectionId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code_generation_connection_id: Option<String>,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "createdAt")]
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub id: String,
    #[serde(rename = "idempotencyKey")]
    #[serde(default)]
    pub idempotency_key: String,
    #[serde(rename = "organizationId")]
    #[serde(default)]
    pub organization_id: String,
    #[serde(default)]
    pub recipe: WebsiteSdkDraftStatusResponseAttemptsItemRecipe,
    #[serde(rename = "requestDigest")]
    #[serde(default)]
    pub request_digest: String,
    #[serde(rename = "setupPath")]
    pub setup_path: WebsiteSdkDraftStatusResponseAttemptsItemSetupPath,
    pub state: WebsiteSdkDraftStatusResponseAttemptsItemState,
    #[serde(default)]
    pub target: WebsiteSdkDraftStatusResponseAttemptsItemTarget,
    /// Milliseconds since the Unix epoch in UTC.
    #[serde(rename = "updatedAt")]
    #[serde(default)]
    pub updated_at: i64,
}

impl WebsiteSdkDraftStatusResponseAttemptsItem {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemBuilder {
    base: Option<WebsiteSdkDraftStatusResponseAttemptsItemBase>,
    consent: Option<WebsiteSdkDraftStatusResponseAttemptsItemConsent>,
    contract_version: Option<String>,
    code_generation_connection_id: Option<String>,
    created_at: Option<i64>,
    id: Option<String>,
    idempotency_key: Option<String>,
    organization_id: Option<String>,
    recipe: Option<WebsiteSdkDraftStatusResponseAttemptsItemRecipe>,
    request_digest: Option<String>,
    setup_path: Option<WebsiteSdkDraftStatusResponseAttemptsItemSetupPath>,
    state: Option<WebsiteSdkDraftStatusResponseAttemptsItemState>,
    target: Option<WebsiteSdkDraftStatusResponseAttemptsItemTarget>,
    updated_at: Option<i64>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemBuilder {
    pub fn base(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemBase) -> Self {
        self.base = Some(value);
        self
    }

    pub fn consent(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemConsent) -> Self {
        self.consent = Some(value);
        self
    }

    pub fn contract_version(mut self, value: impl Into<String>) -> Self {
        self.contract_version = Some(value.into());
        self
    }

    pub fn code_generation_connection_id(mut self, value: impl Into<String>) -> Self {
        self.code_generation_connection_id = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: i64) -> Self {
        self.created_at = Some(value);
        self
    }

    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn idempotency_key(mut self, value: impl Into<String>) -> Self {
        self.idempotency_key = Some(value.into());
        self
    }

    pub fn organization_id(mut self, value: impl Into<String>) -> Self {
        self.organization_id = Some(value.into());
        self
    }

    pub fn recipe(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemRecipe) -> Self {
        self.recipe = Some(value);
        self
    }

    pub fn request_digest(mut self, value: impl Into<String>) -> Self {
        self.request_digest = Some(value.into());
        self
    }

    pub fn setup_path(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemSetupPath) -> Self {
        self.setup_path = Some(value);
        self
    }

    pub fn state(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemState) -> Self {
        self.state = Some(value);
        self
    }

    pub fn target(mut self, value: WebsiteSdkDraftStatusResponseAttemptsItemTarget) -> Self {
        self.target = Some(value);
        self
    }

    pub fn updated_at(mut self, value: i64) -> Self {
        self.updated_at = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`base`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::base)
    /// - [`consent`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::consent)
    /// - [`contract_version`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::contract_version)
    /// - [`created_at`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::created_at)
    /// - [`id`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::id)
    /// - [`idempotency_key`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::idempotency_key)
    /// - [`organization_id`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::organization_id)
    /// - [`recipe`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::recipe)
    /// - [`request_digest`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::request_digest)
    /// - [`setup_path`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::setup_path)
    /// - [`state`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::state)
    /// - [`target`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::target)
    /// - [`updated_at`](WebsiteSdkDraftStatusResponseAttemptsItemBuilder::updated_at)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItem, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItem {
            base: self.base.ok_or_else(|| BuildError::missing_field("base"))?,
            consent: self.consent.ok_or_else(|| BuildError::missing_field("consent"))?,
            contract_version: self.contract_version.ok_or_else(|| BuildError::missing_field("contract_version"))?,
            code_generation_connection_id: self.code_generation_connection_id,
            created_at: self.created_at.ok_or_else(|| BuildError::missing_field("created_at"))?,
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            idempotency_key: self.idempotency_key.ok_or_else(|| BuildError::missing_field("idempotency_key"))?,
            organization_id: self.organization_id.ok_or_else(|| BuildError::missing_field("organization_id"))?,
            recipe: self.recipe.ok_or_else(|| BuildError::missing_field("recipe"))?,
            request_digest: self.request_digest.ok_or_else(|| BuildError::missing_field("request_digest"))?,
            setup_path: self.setup_path.ok_or_else(|| BuildError::missing_field("setup_path"))?,
            state: self.state.ok_or_else(|| BuildError::missing_field("state"))?,
            target: self.target.ok_or_else(|| BuildError::missing_field("target"))?,
            updated_at: self.updated_at.ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
