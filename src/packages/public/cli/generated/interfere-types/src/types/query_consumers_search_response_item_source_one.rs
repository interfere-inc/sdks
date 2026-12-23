pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryConsumersSearchResponseItemSourceOne {
    pub name: QueryConsumersSearchResponseItemSourceOneName,
    pub r#type: QueryConsumersSearchResponseItemSourceOneType,
}

impl QueryConsumersSearchResponseItemSourceOne {
    pub fn builder() -> QueryConsumersSearchResponseItemSourceOneBuilder {
        <QueryConsumersSearchResponseItemSourceOneBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryConsumersSearchResponseItemSourceOneBuilder {
    name: Option<QueryConsumersSearchResponseItemSourceOneName>,
    r#type: Option<QueryConsumersSearchResponseItemSourceOneType>,
}

impl QueryConsumersSearchResponseItemSourceOneBuilder {
    pub fn name(mut self, value: QueryConsumersSearchResponseItemSourceOneName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryConsumersSearchResponseItemSourceOneType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryConsumersSearchResponseItemSourceOne`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryConsumersSearchResponseItemSourceOneBuilder::name)
    /// - [`r#type`](QueryConsumersSearchResponseItemSourceOneBuilder::r#type)
    pub fn build(self) -> Result<QueryConsumersSearchResponseItemSourceOne, BuildError> {
        Ok(QueryConsumersSearchResponseItemSourceOne {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
