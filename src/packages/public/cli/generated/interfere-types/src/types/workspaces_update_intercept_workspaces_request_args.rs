pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateInterceptWorkspacesRequestArgs {
    #[serde(rename = "interceptAgreementId")]
    #[serde(default)]
    pub intercept_agreement_id: String,
    #[serde(rename = "interceptEnabled")]
    #[serde(default)]
    pub intercept_enabled: bool,
}

impl UpdateInterceptWorkspacesRequestArgs {
    pub fn builder() -> UpdateInterceptWorkspacesRequestArgsBuilder {
        <UpdateInterceptWorkspacesRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateInterceptWorkspacesRequestArgsBuilder {
    intercept_agreement_id: Option<String>,
    intercept_enabled: Option<bool>,
}

impl UpdateInterceptWorkspacesRequestArgsBuilder {
    pub fn intercept_agreement_id(mut self, value: impl Into<String>) -> Self {
        self.intercept_agreement_id = Some(value.into());
        self
    }

    pub fn intercept_enabled(mut self, value: bool) -> Self {
        self.intercept_enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateInterceptWorkspacesRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`intercept_agreement_id`](UpdateInterceptWorkspacesRequestArgsBuilder::intercept_agreement_id)
    /// - [`intercept_enabled`](UpdateInterceptWorkspacesRequestArgsBuilder::intercept_enabled)
    pub fn build(self) -> Result<UpdateInterceptWorkspacesRequestArgs, BuildError> {
        Ok(UpdateInterceptWorkspacesRequestArgs {
            intercept_agreement_id: self.intercept_agreement_id.ok_or_else(|| BuildError::missing_field("intercept_agreement_id"))?,
            intercept_enabled: self.intercept_enabled.ok_or_else(|| BuildError::missing_field("intercept_enabled"))?,
        })
    }
}
