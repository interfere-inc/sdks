pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListLinearTeamsResponseTeamsItem {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub key: String,
    #[serde(rename = "parentName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_name: Option<String>,
}

impl ListLinearTeamsResponseTeamsItem {
    pub fn builder() -> ListLinearTeamsResponseTeamsItemBuilder {
        <ListLinearTeamsResponseTeamsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListLinearTeamsResponseTeamsItemBuilder {
    id: Option<String>,
    name: Option<String>,
    key: Option<String>,
    parent_name: Option<String>,
}

impl ListLinearTeamsResponseTeamsItemBuilder {
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn key(mut self, value: impl Into<String>) -> Self {
        self.key = Some(value.into());
        self
    }

    pub fn parent_name(mut self, value: impl Into<String>) -> Self {
        self.parent_name = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`ListLinearTeamsResponseTeamsItem`].
    /// This method will fail if any of the following fields are not set:
    /// - [`id`](ListLinearTeamsResponseTeamsItemBuilder::id)
    /// - [`name`](ListLinearTeamsResponseTeamsItemBuilder::name)
    /// - [`key`](ListLinearTeamsResponseTeamsItemBuilder::key)
    pub fn build(self) -> Result<ListLinearTeamsResponseTeamsItem, BuildError> {
        Ok(ListLinearTeamsResponseTeamsItem {
            id: self.id.ok_or_else(|| BuildError::missing_field("id"))?,
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            key: self.key.ok_or_else(|| BuildError::missing_field("key"))?,
            parent_name: self.parent_name,
        })
    }
}
