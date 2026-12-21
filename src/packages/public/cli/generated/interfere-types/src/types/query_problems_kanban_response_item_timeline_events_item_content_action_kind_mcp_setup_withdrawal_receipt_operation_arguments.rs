pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArguments {
    pub kind: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsKind,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub arguments: HashMap<String, serde_json::Value>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArguments {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsBuilder {
    kind: Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsKind>,
    name: Option<String>,
    arguments: Option<HashMap<String, serde_json::Value>>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsBuilder {
    pub fn kind(mut self, value: QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsKind) -> Self {
        self.kind = Some(value);
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn arguments(mut self, value: HashMap<String, serde_json::Value>) -> Self {
        self.arguments = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArguments`].
    /// This method will fail if any of the following fields are not set:
    /// - [`kind`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsBuilder::kind)
    /// - [`name`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsBuilder::name)
    /// - [`arguments`](QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArgumentsBuilder::arguments)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArguments, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKindMcpSetupWithdrawalReceiptOperationArguments {
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            arguments: self.arguments.ok_or_else(|| BuildError::missing_field("arguments"))?,
        })
    }
}
