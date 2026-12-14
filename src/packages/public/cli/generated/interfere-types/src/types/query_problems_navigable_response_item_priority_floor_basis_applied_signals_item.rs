pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub key: QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemKey,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub contribution: f64,
}

impl QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub fn builder() -> QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
        <QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    key: Option<QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemKey>,
    contribution: Option<f64>,
}

impl QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    pub fn key(mut self, value: QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn contribution(mut self, value: f64) -> Self {
        self.contribution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::key)
    /// - [`contribution`](QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::contribution)
    pub fn build(self) -> Result<QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItem, BuildError> {
        Ok(QueryProblemsNavigableResponseItemPriorityFloorBasisAppliedSignalsItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            contribution: self.contribution.ok_or_else(|| BuildError::missing_field("contribution"))?,
        })
    }
}
