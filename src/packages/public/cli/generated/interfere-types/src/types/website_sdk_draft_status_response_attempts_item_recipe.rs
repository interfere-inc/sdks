pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemRecipe {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub version: i64,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemRecipe {
    pub fn builder() -> WebsiteSdkDraftStatusResponseAttemptsItemRecipeBuilder {
        <WebsiteSdkDraftStatusResponseAttemptsItemRecipeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WebsiteSdkDraftStatusResponseAttemptsItemRecipeBuilder {
    id: Option<String>,
    version: Option<i64>,
}

impl WebsiteSdkDraftStatusResponseAttemptsItemRecipeBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WebsiteSdkDraftStatusResponseAttemptsItemRecipe`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](WebsiteSdkDraftStatusResponseAttemptsItemRecipeBuilder::id)
    /// - [`version`](WebsiteSdkDraftStatusResponseAttemptsItemRecipeBuilder::version)
    pub fn build(self) -> Result<WebsiteSdkDraftStatusResponseAttemptsItemRecipe, BuildError> {
        Ok(WebsiteSdkDraftStatusResponseAttemptsItemRecipe {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
