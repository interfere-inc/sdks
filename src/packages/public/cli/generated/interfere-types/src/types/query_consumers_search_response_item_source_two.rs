pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryConsumersSearchResponseItemSourceTwo {
    pub name: QueryConsumersSearchResponseItemSourceTwoName,
    pub r#type: QueryConsumersSearchResponseItemSourceTwoType,
}

impl QueryConsumersSearchResponseItemSourceTwo {
    pub fn builder() -> QueryConsumersSearchResponseItemSourceTwoBuilder {
        <QueryConsumersSearchResponseItemSourceTwoBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryConsumersSearchResponseItemSourceTwoBuilder {
    name: Option<QueryConsumersSearchResponseItemSourceTwoName>,
    r#type: Option<QueryConsumersSearchResponseItemSourceTwoType>,
}

impl QueryConsumersSearchResponseItemSourceTwoBuilder {
    pub fn name(mut self, value: QueryConsumersSearchResponseItemSourceTwoName) -> Self {
        self.name = Some(value);
        self
    }

    pub fn r#type(mut self, value: QueryConsumersSearchResponseItemSourceTwoType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryConsumersSearchResponseItemSourceTwo`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryConsumersSearchResponseItemSourceTwoBuilder::name)
    /// - [`r#type`](QueryConsumersSearchResponseItemSourceTwoBuilder::r#type)
    pub fn build(self) -> Result<QueryConsumersSearchResponseItemSourceTwo, BuildError> {
        Ok(QueryConsumersSearchResponseItemSourceTwo {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
