pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ConnectionProviderMetadataFifteenProvider {
    #[serde(rename = "codex")]
    Codex,
}
impl fmt::Display for ConnectionProviderMetadataFifteenProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Codex => "codex",
        };
        write!(f, "{}", s)
    }
}
