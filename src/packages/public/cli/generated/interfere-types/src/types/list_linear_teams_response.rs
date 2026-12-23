pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct ListLinearTeamsResponse {
    #[serde(default)]
    pub teams: Vec<ListLinearTeamsResponseTeamsItem>,
}

impl ListLinearTeamsResponse {
    pub fn builder() -> ListLinearTeamsResponseBuilder {
        <ListLinearTeamsResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ListLinearTeamsResponseBuilder {
    teams: Option<Vec<ListLinearTeamsResponseTeamsItem>>,
}

impl ListLinearTeamsResponseBuilder {
    pub fn teams(mut self, value: Vec<ListLinearTeamsResponseTeamsItem>) -> Self {
        self.teams = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`ListLinearTeamsResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`teams`](ListLinearTeamsResponseBuilder::teams)
    pub fn build(self) -> Result<ListLinearTeamsResponse, BuildError> {
        Ok(ListLinearTeamsResponse {
            teams: self.teams.ok_or_else(|| BuildError::missing_field("teams"))?,
        })
    }
}
