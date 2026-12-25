pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum QueryFindingsListByProblemResponseItemDetailsKind {
    #[serde(rename = "vulnerability")]
    Vulnerability,
}
impl fmt::Display for QueryFindingsListByProblemResponseItemDetailsKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Vulnerability => "vulnerability",
        };
        write!(f, "{}", s)
    }
}
