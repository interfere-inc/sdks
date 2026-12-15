pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PaymentRequiredErrorBodyCode {
    #[serde(rename = "INGEST_SUBSCRIPTION_REQUIRED")]
    IngestSubscriptionRequired,
}
impl fmt::Display for PaymentRequiredErrorBodyCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Self::IngestSubscriptionRequired => "INGEST_SUBSCRIPTION_REQUIRED",
        };
        write!(f, "{}", s)
    }
}
