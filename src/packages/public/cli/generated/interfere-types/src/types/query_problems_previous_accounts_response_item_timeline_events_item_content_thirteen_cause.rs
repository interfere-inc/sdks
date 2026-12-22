pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCause>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseConfidence>,
    #[serde(rename = "nextStep")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrection>,
    pub doc: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseDoc,
    #[serde(rename = "openFailures")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_failures: Option<Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseOpenFailuresItem>>,
    #[serde(rename = "publicContractReceipts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_contract_receipts: Option<Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCausePublicContractReceiptsItem>>,
    #[serde(default)]
    pub summary: String,
    /// A short title for this block, around 30 characters. Name what the block tells the reader, not the investigation stage. The card truncates what does not fit, so a longer title costs the tail of the label and nothing else.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unconfirmed: Option<String>,
    #[serde(default)]
    pub version: String,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause {
    pub fn builder() -> QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseBuilder {
        <QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseBuilder {
    cause: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCause>,
    confidence: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseConfidence>,
    next_step: Option<String>,
    correction: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrection>,
    doc: Option<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseDoc>,
    open_failures: Option<Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseOpenFailuresItem>>,
    public_contract_receipts: Option<Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCausePublicContractReceiptsItem>>,
    summary: Option<String>,
    title: Option<String>,
    unconfirmed: Option<String>,
    version: Option<String>,
}

impl QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseBuilder {
    pub fn cause(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCause) -> Self {
        self.cause = Some(value);
        self
    }

    pub fn confidence(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseConfidence) -> Self {
        self.confidence = Some(value);
        self
    }

    pub fn next_step(mut self, value: impl Into<String>) -> Self {
        self.next_step = Some(value.into());
        self
    }

    pub fn correction(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseCorrection) -> Self {
        self.correction = Some(value);
        self
    }

    pub fn doc(mut self, value: QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseDoc) -> Self {
        self.doc = Some(value);
        self
    }

    pub fn open_failures(mut self, value: Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseOpenFailuresItem>) -> Self {
        self.open_failures = Some(value);
        self
    }

    pub fn public_contract_receipts(mut self, value: Vec<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCausePublicContractReceiptsItem>) -> Self {
        self.public_contract_receipts = Some(value);
        self
    }

    pub fn summary(mut self, value: impl Into<String>) -> Self {
        self.summary = Some(value.into());
        self
    }

    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    pub fn unconfirmed(mut self, value: impl Into<String>) -> Self {
        self.unconfirmed = Some(value.into());
        self
    }

    pub fn version(mut self, value: impl Into<String>) -> Self {
        self.version = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause`].
    /// This method will fail if any of the following fields are not set:
    /// - [`doc`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseBuilder::doc)
    /// - [`summary`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseBuilder::summary)
    /// - [`version`](QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCauseBuilder::version)
    pub fn build(self) -> Result<QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause, BuildError> {
        Ok(QueryProblemsPreviousAccountsResponseItemTimelineEventsItemContentThirteenCause {
            cause: self.cause,
            confidence: self.confidence,
            next_step: self.next_step,
            correction: self.correction,
            doc: self.doc.ok_or_else(|| BuildError::missing_field("doc"))?,
            open_failures: self.open_failures,
            public_contract_receipts: self.public_contract_receipts,
            summary: self.summary.ok_or_else(|| BuildError::missing_field("summary"))?,
            title: self.title,
            unconfirmed: self.unconfirmed,
            version: self.version.ok_or_else(|| BuildError::missing_field("version"))?,
        })
    }
}
