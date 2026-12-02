pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneKind {
    #[serde(rename = "resources")]
    Resources,
}
impl fmt::Display for ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationOneKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Resources => "resources",
        };
        write!(f, "{}", s)
    }
}
