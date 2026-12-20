pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ConnectionProviderMetadataFourteenProvider {
    #[serde(rename = "claude")]
    Claude,
}
impl fmt::Display for ConnectionProviderMetadataFourteenProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Claude => "claude",
        };
        write!(f, "{}", s)
    }
}
