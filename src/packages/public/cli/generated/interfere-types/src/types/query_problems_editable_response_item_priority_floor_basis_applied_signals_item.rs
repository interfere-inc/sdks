pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub key: QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemKey,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub contribution: f64,
}

impl QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItem {
    pub fn builder() -> QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
        <QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    key: Option<QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemKey>,
    contribution: Option<f64>,
}

impl QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder {
    pub fn key(mut self, value: QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn contribution(mut self, value: f64) -> Self {
        self.contribution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::key)
    /// - [`contribution`](QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItemBuilder::contribution)
    pub fn build(self) -> Result<QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItem, BuildError> {
        Ok(QueryProblemsEditableResponseItemPriorityFloorBasisAppliedSignalsItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            contribution: self.contribution.ok_or_else(|| BuildError::missing_field("contribution"))?,
        })
    }
}
