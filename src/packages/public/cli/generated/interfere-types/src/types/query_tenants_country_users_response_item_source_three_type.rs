pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryTenantsCountryUsersResponseItemSourceThreeType {
    #[serde(rename = "custom")]
    Custom,
}
impl fmt::Display for QueryTenantsCountryUsersResponseItemSourceThreeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Custom => "custom",
        };
        write!(f, "{}", s)
    }
}
