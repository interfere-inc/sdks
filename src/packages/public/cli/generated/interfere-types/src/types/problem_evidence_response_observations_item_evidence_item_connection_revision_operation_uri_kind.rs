pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriKind {
    #[serde(rename = "resource")]
    Resource,
}
impl fmt::Display for ProblemEvidenceResponseObservationsItemEvidenceItemConnectionRevisionOperationUriKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Resource => "resource",
        };
        write!(f, "{}", s)
    }
}
