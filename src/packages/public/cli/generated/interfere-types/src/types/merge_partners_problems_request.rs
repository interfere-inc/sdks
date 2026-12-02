pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct MergePartnersProblemsRequest {
    #[serde(default)]
    pub args: MergePartnersProblemsRequestArgs,
}

impl MergePartnersProblemsRequest {
    pub fn builder() -> MergePartnersProblemsRequestBuilder {
        <MergePartnersProblemsRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct MergePartnersProblemsRequestBuilder {
    args: Option<MergePartnersProblemsRequestArgs>,
}

impl MergePartnersProblemsRequestBuilder {
    pub fn args(mut self, value: MergePartnersProblemsRequestArgs) -> Self {
        self.args = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`MergePartnersProblemsRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`args`](MergePartnersProblemsRequestBuilder::args)
    pub fn build(self) -> Result<MergePartnersProblemsRequest, BuildError> {
        Ok(MergePartnersProblemsRequest {
            args: self.args.ok_or_else(|| BuildError::missing_field("args"))?,
        })
    }
}

