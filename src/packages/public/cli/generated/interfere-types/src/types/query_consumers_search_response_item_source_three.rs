pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct QueryConsumersSearchResponseItemSourceThree {
    #[serde(default)]
    pub name: String,
    pub r#type: QueryConsumersSearchResponseItemSourceThreeType,
}

impl QueryConsumersSearchResponseItemSourceThree {
    pub fn builder() -> QueryConsumersSearchResponseItemSourceThreeBuilder {
        <QueryConsumersSearchResponseItemSourceThreeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryConsumersSearchResponseItemSourceThreeBuilder {
    name: Option<String>,
    r#type: Option<QueryConsumersSearchResponseItemSourceThreeType>,
}

impl QueryConsumersSearchResponseItemSourceThreeBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn r#type(mut self, value: QueryConsumersSearchResponseItemSourceThreeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`QueryConsumersSearchResponseItemSourceThree`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryConsumersSearchResponseItemSourceThreeBuilder::name)
    /// - [`r#type`](QueryConsumersSearchResponseItemSourceThreeBuilder::r#type)
    pub fn build(self) -> Result<QueryConsumersSearchResponseItemSourceThree, BuildError> {
        Ok(QueryConsumersSearchResponseItemSourceThree {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
