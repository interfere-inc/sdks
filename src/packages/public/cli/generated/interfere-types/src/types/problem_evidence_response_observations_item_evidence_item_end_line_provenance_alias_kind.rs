pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasKind {
    #[serde(rename = "npm-registry")]
    NpmRegistry,
}
impl fmt::Display for ProblemEvidenceResponseObservationsItemEvidenceItemEndLineProvenanceAliasKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::NpmRegistry => "npm-registry",
        };
        write!(f, "{}", s)
    }
}
