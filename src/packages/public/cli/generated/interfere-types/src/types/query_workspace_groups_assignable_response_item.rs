pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryWorkspaceGroupsAssignableResponseItem {
    #[serde(default)]
    pub id: String,
    pub source: QueryWorkspaceGroupsAssignableResponseItemSource,
    #[serde(default)]
    pub handle: String,
    #[serde(default)]
    pub name: String,
    #[serde(rename = "memberCount")]
    #[serde(default)]
    pub member_count: i64,
}

impl QueryWorkspaceGroupsAssignableResponseItem {
    pub fn builder() -> QueryWorkspaceGroupsAssignableResponseItemBuilder {
        <QueryWorkspaceGroupsAssignableResponseItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryWorkspaceGroupsAssignableResponseItemBuilder {
    id: Option<String>,
    source: Option<QueryWorkspaceGroupsAssignableResponseItemSource>,
    handle: Option<String>,
    name: Option<String>,
    member_count: Option<i64>,
}

impl QueryWorkspaceGroupsAssignableResponseItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn source(mut self, value: QueryWorkspaceGroupsAssignableResponseItemSource) -> Self {
        self.source = Some(value);
        self
    }

    pub fn handle(mut self, value: impl Into<String>) -> Self {
        self.handle = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn member_count(mut self, value: i64) -> Self {
        self.member_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryWorkspaceGroupsAssignableResponseItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](QueryWorkspaceGroupsAssignableResponseItemBuilder::id)
    /// - [`source`](QueryWorkspaceGroupsAssignableResponseItemBuilder::source)
    /// - [`handle`](QueryWorkspaceGroupsAssignableResponseItemBuilder::handle)
    /// - [`name`](QueryWorkspaceGroupsAssignableResponseItemBuilder::name)
    /// - [`member_count`](QueryWorkspaceGroupsAssignableResponseItemBuilder::member_count)
    pub fn build(self) -> Result<QueryWorkspaceGroupsAssignableResponseItem, BuildError> {
        Ok(QueryWorkspaceGroupsAssignableResponseItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            source: self.source.ok_or_else(|| BuildError::missing_field("source"))?,
            handle: self.handle.ok_or_else(|| BuildError::missing_field("handle"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            member_count: self.member_count.ok_or_else(|| BuildError::missing_field("member_count"))?,
        })
    }
}
