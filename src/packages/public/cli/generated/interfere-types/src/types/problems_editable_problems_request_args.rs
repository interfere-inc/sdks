pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EditableProblemsRequestArgs {
    pub basis: EditableProblemsRequestArgsBasis,
}

impl EditableProblemsRequestArgs {
    pub fn builder() -> EditableProblemsRequestArgsBuilder {
        <EditableProblemsRequestArgsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct EditableProblemsRequestArgsBuilder {
    basis: Option<EditableProblemsRequestArgsBasis>,
}

impl EditableProblemsRequestArgsBuilder {
    pub fn basis(mut self, value: EditableProblemsRequestArgsBasis) -> Self {
        self.basis = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`EditableProblemsRequestArgs`].
    /// This method will fail if any of the following fields are not set:
    /// - [`basis`](EditableProblemsRequestArgsBuilder::basis)
    pub fn build(self) -> Result<EditableProblemsRequestArgs, BuildError> {
        Ok(EditableProblemsRequestArgs {
            basis: self.basis.ok_or_else(|| BuildError::missing_field("basis"))?,
        })
    }
}
