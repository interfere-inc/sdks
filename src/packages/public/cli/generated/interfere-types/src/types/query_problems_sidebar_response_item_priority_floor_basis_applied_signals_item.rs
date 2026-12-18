pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub key: QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemKey,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub contribution: f64,
}

impl QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub fn builder() -> QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
        <QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    key: Option<QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemKey>,
    contribution: Option<f64>,
}

impl QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    pub fn key(mut self, value: QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn contribution(mut self, value: f64) -> Self {
        self.contribution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::key)
    /// - [`contribution`](QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::contribution)
    pub fn build(self) -> Result<QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItem, BuildError> {
        Ok(QueryProblemsSidebarResponseItemPriorityFloorBasisAppliedSignalsItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            contribution: self.contribution.ok_or_else(|| BuildError::missing_field("contribution"))?,
        })
    }
}
