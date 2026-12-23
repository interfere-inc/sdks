pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MutationIntegrationsUpdateLinearFixTicketsResponse {
    #[serde(default)]
    pub success: bool,
}

impl MutationIntegrationsUpdateLinearFixTicketsResponse {
    pub fn builder() -> MutationIntegrationsUpdateLinearFixTicketsResponseBuilder {
        <MutationIntegrationsUpdateLinearFixTicketsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MutationIntegrationsUpdateLinearFixTicketsResponseBuilder {
    success: Option<bool>,
}

impl MutationIntegrationsUpdateLinearFixTicketsResponseBuilder {
    pub fn success(mut self, value: bool) -> Self {
        self.success = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MutationIntegrationsUpdateLinearFixTicketsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`success`](MutationIntegrationsUpdateLinearFixTicketsResponseBuilder::success)
    pub fn build(self) -> Result<MutationIntegrationsUpdateLinearFixTicketsResponse, BuildError> {
        Ok(MutationIntegrationsUpdateLinearFixTicketsResponse {
            success: self.success.ok_or_else(|| BuildError::missing_field("success"))?,
        })
    }
}
