pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItem {
    pub key: QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemKey,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub contribution: f64,
}

impl QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItem {
    pub fn builder() -> QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemBuilder {
        <QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemBuilder {
    key: Option<QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemKey>,
    contribution: Option<f64>,
}

impl QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemBuilder {
    pub fn key(mut self, value: QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemKey) -> Self {
        self.key = Some(value);
        self
    }

    pub fn contribution(mut self, value: f64) -> Self {
        self.contribution = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`key`](QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemBuilder::key)
    /// - [`contribution`](QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItemBuilder::contribution)
    pub fn build(self) -> Result<QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItem, BuildError> {
        Ok(QueryProblemsEditablePropertiesResponsePriorityFloorBasisAppliedSignalsItem {
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            contribution: self.contribution.ok_or_else(|| BuildError::missing_field("contribution"))?,
        })
    }
}
