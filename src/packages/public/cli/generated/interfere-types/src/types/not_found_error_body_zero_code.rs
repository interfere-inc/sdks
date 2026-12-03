pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum NotFoundErrorBodyZeroCode {
    #[serde(rename = "USER_NOT_FOUND")]
    UserNotFound,
}
impl fmt::Display for NotFoundErrorBodyZeroCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::UserNotFound => "USER_NOT_FOUND",
        };
        write!(f, "{}", s)
    }
}
