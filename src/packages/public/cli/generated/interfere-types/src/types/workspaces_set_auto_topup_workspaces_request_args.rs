pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct SetAutoTopupWorkspacesRequestArgs {
    #[serde(rename = "thresholdDollars")]
    #[serde(default)]
    pub threshold_dollars: i64,
    #[serde(rename = "topupDollars")]
    #[serde(default)]
    pub topup_dollars: i64,
}

impl SetAutoTopupWorkspacesRequestArgs {
    pub fn builder() -> SetAutoTopupWorkspacesRequestArgsBuilder {
        <SetAutoTopupWorkspacesRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetAutoTopupWorkspacesRequestArgsBuilder {
    threshold_dollars: Option<i64>,
    topup_dollars: Option<i64>,
}

impl SetAutoTopupWorkspacesRequestArgsBuilder {
    pub fn threshold_dollars(mut self, value: i64) -> Self {
        self.threshold_dollars = Some(value);
        self
    }

    pub fn topup_dollars(mut self, value: i64) -> Self {
        self.topup_dollars = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetAutoTopupWorkspacesRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`threshold_dollars`](SetAutoTopupWorkspacesRequestArgsBuilder::threshold_dollars)
    /// - [`topup_dollars`](SetAutoTopupWorkspacesRequestArgsBuilder::topup_dollars)
    pub fn build(self) -> Result<SetAutoTopupWorkspacesRequestArgs, BuildError> {
        Ok(SetAutoTopupWorkspacesRequestArgs {
            threshold_dollars: self.threshold_dollars.ok_or_else(|| BuildError::missing_field("threshold_dollars"))?,
            topup_dollars: self.topup_dollars.ok_or_else(|| BuildError::missing_field("topup_dollars"))?,
        })
    }
}
