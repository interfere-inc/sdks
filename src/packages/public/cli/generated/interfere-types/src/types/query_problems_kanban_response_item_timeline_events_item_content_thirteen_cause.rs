pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cause: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCause>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confidence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseConfidence>,
    #[serde(rename = "nextStep")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_step: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrection>,
    pub doc: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDoc,
    #[serde(rename = "openFailures")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open_failures: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseOpenFailuresItem>>,
    #[serde(rename = "publicContractReceipts")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_contract_receipts: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCausePublicContractReceiptsItem>>,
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

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseBuilder {
    cause: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCause>,
    confidence: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseConfidence>,
    next_step: Option<String>,
    correction: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrection>,
    doc: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDoc>,
    open_failures: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseOpenFailuresItem>>,
    public_contract_receipts: Option<Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCausePublicContractReceiptsItem>>,
    summary: Option<String>,
    title: Option<String>,
    unconfirmed: Option<String>,
    version: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseBuilder {
    pub fn cause(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCause) -> Self {
        self.cause = Some(value);
        self
    }

    pub fn confidence(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseConfidence) -> Self {
        self.confidence = Some(value);
        self
    }

    pub fn next_step(mut self, value: impl Into<String>) -> Self {
        self.next_step = Some(value.into());
        self
    }

    pub fn correction(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseCorrection) -> Self {
        self.correction = Some(value);
        self
    }

    pub fn doc(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseDoc) -> Self {
        self.doc = Some(value);
        self
    }

    pub fn open_failures(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseOpenFailuresItem>) -> Self {
        self.open_failures = Some(value);
        self
    }

    pub fn public_contract_receipts(mut self, value: Vec<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCausePublicContractReceiptsItem>) -> Self {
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

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause`].
    /// This method will fail if any of the following fields are not set:
    /// - [`doc`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseBuilder::doc)
    /// - [`summary`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseBuilder::summary)
    /// - [`version`](QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCauseBuilder::version)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteenCause {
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
