pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryConsumersSearchResponseItemSourceZero {
    pub name: QueryConsumersSearchResponseItemSourceZeroName,
    pub r#type: QueryConsumersSearchResponseItemSourceZeroType,
}

impl QueryConsumersSearchResponseItemSourceZero {
    pub fn builder() -> QueryConsumersSearchResponseItemSourceZeroBuilder {
        <QueryConsumersSearchResponseItemSourceZeroBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryConsumersSearchResponseItemSourceZeroBuilder {
    name: Option<QueryConsumersSearchResponseItemSourceZeroName>,
    r#type: Option<QueryConsumersSearchResponseItemSourceZeroType>,
}

impl QueryConsumersSearchResponseItemSourceZeroBuilder {
    pub fn name(mut self, value: QueryConsumersSearchResponseItemSourceZeroName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryConsumersSearchResponseItemSourceZeroType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryConsumersSearchResponseItemSourceZero`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryConsumersSearchResponseItemSourceZeroBuilder::name)
    /// - [`r#type`](QueryConsumersSearchResponseItemSourceZeroBuilder::r#type)
    pub fn build(self) -> Result<QueryConsumersSearchResponseItemSourceZero, BuildError> {
        Ok(QueryConsumersSearchResponseItemSourceZero {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
