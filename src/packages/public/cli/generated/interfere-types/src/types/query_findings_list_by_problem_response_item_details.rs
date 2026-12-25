pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryFindingsListByProblemResponseItemDetails {
    pub kind: QueryFindingsListByProblemResponseItemDetailsKind,
    #[serde(rename = "auditId")]
    #[serde(default)]
    pub audit_id: String,
    #[serde(default)]
    pub commit: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub line: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default)]
    pub severity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<String>,
    pub verdict: QueryFindingsListByProblemResponseItemDetailsVerdict,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attacker: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(rename = "missingControl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub missing_control: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub impact: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
    #[serde(rename = "holdsIf")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub holds_if: Option<String>,
}

impl QueryFindingsListByProblemResponseItemDetails {
    pub fn builder() -> QueryFindingsListByProblemResponseItemDetailsBuilder {
        <QueryFindingsListByProblemResponseItemDetailsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryFindingsListByProblemResponseItemDetailsBuilder {
    kind: Option<QueryFindingsListByProblemResponseItemDetailsKind>,
    audit_id: Option<String>,
    commit: Option<String>,
    title: Option<String>,
    file: Option<String>,
    line: Option<i64>,
    category: Option<String>,
    severity: Option<String>,
    confidence: Option<String>,
    verdict: Option<QueryFindingsListByProblemResponseItemDetailsVerdict>,
    attacker: Option<String>,
    path: Option<String>,
    missing_control: Option<String>,
    impact: Option<String>,
    fix: Option<String>,
    holds_if: Option<String>,
}

impl QueryFindingsListByProblemResponseItemDetailsBuilder {
    pub fn kind(mut self, value: QueryFindingsListByProblemResponseItemDetailsKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn audit_id(mut self, value: impl Into<String>) -> Self {
        self.audit_id = Some(value.into());
        self
    }

    pub fn commit(mut self, value: impl Into<String>) -> Self {
        self.commit = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn file(mut self, value: impl Into<String>) -> Self {
        self.file = Some(value.into());
        self
    }

    pub fn line(mut self, value: i64) -> Self {
        self.line = Some(value);
        self
    }

    pub fn category(mut self, value: impl Into<String>) -> Self {
        self.category = Some(value.into());
        self
    }

    pub fn severity(mut self, value: impl Into<String>) -> Self {
        self.severity = Some(value.into());
        self
    }

    pub fn confidence(mut self, value: impl Into<String>) -> Self {
        self.confidence = Some(value.into());
        self
    }

    pub fn verdict(mut self, value: QueryFindingsListByProblemResponseItemDetailsVerdict) -> Self {
        self.verdict = Some(value);
        self
    }

    pub fn attacker(mut self, value: impl Into<String>) -> Self {
        self.attacker = Some(value.into());
        self
    }

    pub fn path(mut self, value: impl Into<String>) -> Self {
        self.path = Some(value.into());
        self
    }

    pub fn missing_control(mut self, value: impl Into<String>) -> Self {
        self.missing_control = Some(value.into());
        self
    }

    pub fn impact(mut self, value: impl Into<String>) -> Self {
        self.impact = Some(value.into());
        self
    }

    pub fn fix(mut self, value: impl Into<String>) -> Self {
        self.fix = Some(value.into());
        self
    }

    pub fn holds_if(mut self, value: impl Into<String>) -> Self {
        self.holds_if = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryFindingsListByProblemResponseItemDetails`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryFindingsListByProblemResponseItemDetailsBuilder::kind)
    /// - [`audit_id`](QueryFindingsListByProblemResponseItemDetailsBuilder::audit_id)
    /// - [`commit`](QueryFindingsListByProblemResponseItemDetailsBuilder::commit)
    /// - [`title`](QueryFindingsListByProblemResponseItemDetailsBuilder::title)
    /// - [`file`](QueryFindingsListByProblemResponseItemDetailsBuilder::file)
    /// - [`line`](QueryFindingsListByProblemResponseItemDetailsBuilder::line)
    /// - [`severity`](QueryFindingsListByProblemResponseItemDetailsBuilder::severity)
    /// - [`verdict`](QueryFindingsListByProblemResponseItemDetailsBuilder::verdict)
    pub fn build(self) -> Result<QueryFindingsListByProblemResponseItemDetails, BuildError> {
        Ok(QueryFindingsListByProblemResponseItemDetails {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            audit_id: self.audit_id.ok_or_else(|| BuildError::missing_field("audit_id"))?,
            commit: self.commit.ok_or_else(|| BuildError::missing_field("commit"))?,
            title: self.title.ok_or_else(|| BuildError::missing_field("title"))?,
            file: self.file.ok_or_else(|| BuildError::missing_field("file"))?,
            line: self.line.ok_or_else(|| BuildError::missing_field("line"))?,
            category: self.category,
            severity: self.severity.ok_or_else(|| BuildError::missing_field("severity"))?,
            confidence: self.confidence,
            verdict: self.verdict.ok_or_else(|| BuildError::missing_field("verdict"))?,
            attacker: self.attacker,
            path: self.path,
            missing_control: self.missing_control,
            impact: self.impact,
            fix: self.fix,
            holds_if: self.holds_if,
        })
    }
}
