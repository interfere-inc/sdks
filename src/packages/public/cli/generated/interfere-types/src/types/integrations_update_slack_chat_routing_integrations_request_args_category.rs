pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum UpdateSlackChatRoutingIntegrationsRequestArgsCategory {
    #[serde(rename = "problems")]
    Problems,
}
impl fmt::Display for UpdateSlackChatRoutingIntegrationsRequestArgsCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::Problems => "problems",
        };
        write!(f, "{}", s)
    }
}
