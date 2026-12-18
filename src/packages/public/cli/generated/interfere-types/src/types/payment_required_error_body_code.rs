pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PaymentRequiredErrorBodyCode {
    IngestSubscriptionRequired,
    IngestSubscriptionUnknown,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for PaymentRequiredErrorBodyCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::IngestSubscriptionRequired => serializer.serialize_str("INGEST_SUBSCRIPTION_REQUIRED"),
            Self::IngestSubscriptionUnknown => serializer.serialize_str("INGEST_SUBSCRIPTION_UNKNOWN"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for PaymentRequiredErrorBodyCode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "INGEST_SUBSCRIPTION_REQUIRED" => Ok(Self::IngestSubscriptionRequired),
            "INGEST_SUBSCRIPTION_UNKNOWN" => Ok(Self::IngestSubscriptionUnknown),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for PaymentRequiredErrorBodyCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IngestSubscriptionRequired => write!(f, "INGEST_SUBSCRIPTION_REQUIRED"),
            Self::IngestSubscriptionUnknown => write!(f, "INGEST_SUBSCRIPTION_UNKNOWN"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
