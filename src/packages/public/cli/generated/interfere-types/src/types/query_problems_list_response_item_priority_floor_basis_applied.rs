pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsListResponseItemPriorityFloorBasisApplied {
    #[serde(default)]
    pub version: String,
    #[serde(rename = "evaluatedAt")]
    #[serde(default)]
    pub evaluated_at: i64,
    #[serde(rename = "affectedUsers")]
    #[serde(default)]
    pub affected_users: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub occurrences: Option<i64>,
    #[serde(rename = "activeUsers")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_users: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers::option")]
    pub share: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub assessment: Option<QueryProblemsListResponseItemPriorityFloorBasisAppliedAssessment>,
    #[serde(default)]
    pub signals: Vec<QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItem>,
    #[serde(default)]
    #[serde(with = "crate::core::number_serializers")]
    pub score: f64,
    pub priority: QueryProblemsListResponseItemPriorityFloorBasisAppliedPriority,
    #[serde(default)]
    pub applied: bool,
    #[serde(rename = "heldPriority")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held_priority: Option<QueryProblemsListResponseItemPriorityFloorBasisAppliedHeldPriority>,
}

impl QueryProblemsListResponseItemPriorityFloorBasisApplied {
    pub fn builder() -> QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder {
        <QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder {
    version: Option<String>,
    evaluated_at: Option<i64>,
    affected_users: Option<i64>,
    occurrences: Option<i64>,
    active_users: Option<i64>,
    share: Option<f64>,
    assessment: Option<QueryProblemsListResponseItemPriorityFloorBasisAppliedAssessment>,
    signals: Option<Vec<QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItem>>,
    score: Option<f64>,
    priority: Option<QueryProblemsListResponseItemPriorityFloorBasisAppliedPriority>,
    applied: Option<bool>,
    held_priority: Option<QueryProblemsListResponseItemPriorityFloorBasisAppliedHeldPriority>,
}

impl QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder {
    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    pub fn evaluated_at(mut self, value: i64) -> Self {
        self.evaluated_at = Some(value);
        self
    }

    pub fn affected_users(mut self, value: i64) -> Self {
        self.affected_users = Some(value);
        self
    }

    pub fn occurrences(mut self, value: i64) -> Self {
        self.occurrences = Some(value);
        self
    }

    pub fn active_users(mut self, value: i64) -> Self {
        self.active_users = Some(value);
        self
    }

    pub fn share(mut self, value: f64) -> Self {
        self.share = Some(value);
        self
    }

    pub fn assessment(mut self, value: QueryProblemsListResponseItemPriorityFloorBasisAppliedAssessment) -> Self {
        self.assessment = Some(value);
        self
    }

    pub fn signals(mut self, value: Vec<QueryProblemsListResponseItemPriorityFloorBasisAppliedSignalsItem>) -> Self {
        self.signals = Some(value);
        self
    }

    pub fn score(mut self, value: f64) -> Self {
        self.score = Some(value);
        self
    }

    pub fn priority(mut self, value: QueryProblemsListResponseItemPriorityFloorBasisAppliedPriority) -> Self {
        self.priority = Some(value);
        self
    }

    pub fn applied(mut self, value: bool) -> Self {
        self.applied = Some(value);
        self
    }

    pub fn held_priority(mut self, value: QueryProblemsListResponseItemPriorityFloorBasisAppliedHeldPriority) -> Self {
        self.held_priority = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsListResponseItemPriorityFloorBasisApplied`].
    /// This method will fail if any of the following fields are not set:
    /// - [`version`](QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder::version)
    /// - [`evaluated_at`](QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder::evaluated_at)
    /// - [`affected_users`](QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder::affected_users)
    /// - [`signals`](QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder::signals)
    /// - [`score`](QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder::score)
    /// - [`priority`](QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder::priority)
    /// - [`applied`](QueryProblemsListResponseItemPriorityFloorBasisAppliedBuilder::applied)
    pub fn build(self) -> Result<QueryProblemsListResponseItemPriorityFloorBasisApplied, BuildError> {
        Ok(QueryProblemsListResponseItemPriorityFloorBasisApplied {
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
            evaluated_at: self.evaluated_at.ok_or_else(|| BuildError::missing_field("evaluated_at"))?,
            affected_users: self.affected_users.ok_or_else(|| BuildError::missing_field("affected_users"))?,
            occurrences: self.occurrences,
            active_users: self.active_users,
            share: self.share,
            assessment: self.assessment,
            signals: self.signals.ok_or_else(|| BuildError::missing_field("signals"))?,
            score: self.score.ok_or_else(|| BuildError::missing_field("score"))?,
            priority: self.priority.ok_or_else(|| BuildError::missing_field("priority"))?,
            applied: self.applied.ok_or_else(|| BuildError::missing_field("applied"))?,
            held_priority: self.held_priority,
        })
    }
}
