pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ReadWorkspaceIdentitySecretResponse {
    /// The workspace identify secret, without its value. Null when the workspace has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret: Option<ReadWorkspaceIdentitySecretResponseSecret>,
}

impl ReadWorkspaceIdentitySecretResponse {
    pub fn builder() -> ReadWorkspaceIdentitySecretResponseBuilder {
        <ReadWorkspaceIdentitySecretResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ReadWorkspaceIdentitySecretResponseBuilder {
    secret: Option<ReadWorkspaceIdentitySecretResponseSecret>,
}

impl ReadWorkspaceIdentitySecretResponseBuilder {
    pub fn secret(mut self, value: ReadWorkspaceIdentitySecretResponseSecret) -> Self {
        self.secret = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ReadWorkspaceIdentitySecretResponse`].
    pub fn build(self) -> Result<ReadWorkspaceIdentitySecretResponse, BuildError> {
        Ok(ReadWorkspaceIdentitySecretResponse {
            secret: self.secret,
        })
    }
}
