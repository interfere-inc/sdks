pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub key: QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemKey,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub contribution: f64,
}

impl QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub fn builder() -> QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
        <QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    key: Option<QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemKey>,
    contribution: Option<f64>,
}

impl QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    pub fn key(mut self, value: QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn contribution(mut self, value: f64) -> Self {
        self.contribution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::key)
    /// - [`contribution`](QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::contribution)
    pub fn build(self) -> Result<QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItem, BuildError> {
        Ok(QueryProblemsMergePartnersResponseItemPriorityFloorBasisAppliedSignalsItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            contribution: self.contribution.ok_or_else(|| BuildError::missing_field("contribution"))?,
        })
    }
}
