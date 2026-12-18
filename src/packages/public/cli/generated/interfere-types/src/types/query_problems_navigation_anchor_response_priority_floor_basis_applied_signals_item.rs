pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItem {
    pub key: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemKey,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub contribution: f64,
}

impl QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItem {
    pub fn builder() -> QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemBuilder {
        <QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemBuilder {
    key: Option<QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemKey>,
    contribution: Option<f64>,
}

impl QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemBuilder {
    pub fn key(mut self, value: QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn contribution(mut self, value: f64) -> Self {
        self.contribution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemBuilder::key)
    /// - [`contribution`](QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItemBuilder::contribution)
    pub fn build(self) -> Result<QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItem, BuildError> {
        Ok(QueryProblemsNavigationAnchorResponsePriorityFloorBasisAppliedSignalsItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            contribution: self.contribution.ok_or_else(|| BuildError::missing_field("contribution"))?,
        })
    }
}
