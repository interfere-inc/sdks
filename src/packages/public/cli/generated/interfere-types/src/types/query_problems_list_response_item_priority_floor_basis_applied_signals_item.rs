pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub key: QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemKey,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub contribution: f64,
}

impl QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub fn builder() -> QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
        <QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    key: Option<QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemKey>,
    contribution: Option<f64>,
}

impl QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    pub fn key(mut self, value: QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn contribution(mut self, value: f64) -> Self {
        self.contribution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::key)
    /// - [`contribution`](QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::contribution)
    pub fn build(self) -> Result<QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItem, BuildError> {
        Ok(QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            contribution: self.contribution.ok_or_else(|| BuildError::missing_field("contribution"))?,
        })
    }
}
