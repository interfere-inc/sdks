pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct NavigationAnchorProblemsRequest {
    #[serde(default)]
    pub args: NavigationAnchorProblemsRequestArgs,
}

impl NavigationAnchorProblemsRequest {
    pub fn builder() -> NavigationAnchorProblemsRequestBuilder {
        <NavigationAnchorProblemsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct NavigationAnchorProblemsRequestBuilder {
    args: Option<NavigationAnchorProblemsRequestArgs>,
}

impl NavigationAnchorProblemsRequestBuilder {
    pub fn args(mut self, value: NavigationAnchorProblemsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`NavigationAnchorProblemsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](NavigationAnchorProblemsRequestBuilder::args)
    pub fn build(self) -> Result<NavigationAnchorProblemsRequest, BuildError> {
        Ok(NavigationAnchorProblemsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

