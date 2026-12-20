pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAutoCreatePrsWorkspacesRequestArgs {
    #[serde(rename = "autoCreatePrs")]
    #[serde(default)]
    pub auto_create_prs: bool,
}

impl UpdateAutoCreatePrsWorkspacesRequestArgs {
    pub fn builder() -> UpdateAutoCreatePrsWorkspacesRequestArgsBuilder {
        <UpdateAutoCreatePrsWorkspacesRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAutoCreatePrsWorkspacesRequestArgsBuilder {
    auto_create_prs: Option<bool>,
}

impl UpdateAutoCreatePrsWorkspacesRequestArgsBuilder {
    pub fn auto_create_prs(mut self, value: bool) -> Self {
        self.auto_create_prs = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAutoCreatePrsWorkspacesRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`auto_create_prs`](UpdateAutoCreatePrsWorkspacesRequestArgsBuilder::auto_create_prs)
    pub fn build(self) -> Result<UpdateAutoCreatePrsWorkspacesRequestArgs, BuildError> {
        Ok(UpdateAutoCreatePrsWorkspacesRequestArgs {
            auto_create_prs: self.auto_create_prs.ok_or_else(|| BuildError::missing_field("auto_create_prs"))?,
        })
    }
}
