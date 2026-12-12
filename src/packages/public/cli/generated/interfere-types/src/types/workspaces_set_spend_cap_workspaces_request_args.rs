pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct SetSpendCapWorkspacesRequestArgs {
    #[serde(rename = "capUnit")]
    pub cap_unit: SetSpendCapWorkspacesRequestArgsCapUnit,
    #[serde(rename = "capAmount")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cap_amount: Option<i64>,
}

impl SetSpendCapWorkspacesRequestArgs {
    pub fn builder() -> SetSpendCapWorkspacesRequestArgsBuilder {
        <SetSpendCapWorkspacesRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct SetSpendCapWorkspacesRequestArgsBuilder {
    cap_unit: Option<SetSpendCapWorkspacesRequestArgsCapUnit>,
    cap_amount: Option<i64>,
}

impl SetSpendCapWorkspacesRequestArgsBuilder {
    pub fn cap_unit(mut self, value: SetSpendCapWorkspacesRequestArgsCapUnit) -> Self {
        self.cap_unit = Some(value);
        self
    }

    pub fn cap_amount(mut self, value: i64) -> Self {
        self.cap_amount = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`SetSpendCapWorkspacesRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`cap_unit`](SetSpendCapWorkspacesRequestArgsBuilder::cap_unit)
    pub fn build(self) -> Result<SetSpendCapWorkspacesRequestArgs, BuildError> {
        Ok(SetSpendCapWorkspacesRequestArgs {
            cap_unit: self.cap_unit.ok_or_else(|| BuildError::missing_field("cap_unit"))?,
            cap_amount: self.cap_amount,
        })
    }
}
