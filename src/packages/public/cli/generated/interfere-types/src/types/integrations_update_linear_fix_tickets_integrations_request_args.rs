pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateLinearFixTicketsIntegrationsRequestArgs {
    #[serde(rename = "connectionId")]
    #[serde(default)]
    pub connection_id: String,
    #[serde(default)]
    pub enabled: bool,
}

impl UpdateLinearFixTicketsIntegrationsRequestArgs {
    pub fn builder() -> UpdateLinearFixTicketsIntegrationsRequestArgsBuilder {
        <UpdateLinearFixTicketsIntegrationsRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateLinearFixTicketsIntegrationsRequestArgsBuilder {
    connection_id: Option<String>,
    enabled: Option<bool>,
}

impl UpdateLinearFixTicketsIntegrationsRequestArgsBuilder {
    pub fn connection_id(mut self, value: impl Into<String>) -> Self {
        self.connection_id = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateLinearFixTicketsIntegrationsRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`connection_id`](UpdateLinearFixTicketsIntegrationsRequestArgsBuilder::connection_id)
    /// - [`enabled`](UpdateLinearFixTicketsIntegrationsRequestArgsBuilder::enabled)
    pub fn build(self) -> Result<UpdateLinearFixTicketsIntegrationsRequestArgs, BuildError> {
        Ok(UpdateLinearFixTicketsIntegrationsRequestArgs {
            connection_id: self.connection_id.ok_or_else(|| BuildError::missing_field("connection_id"))?,
            enabled: self.enabled.ok_or_else(|| BuildError::missing_field("enabled"))?,
        })
    }
}
