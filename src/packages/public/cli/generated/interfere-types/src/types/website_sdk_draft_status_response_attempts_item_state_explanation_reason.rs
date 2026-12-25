pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationReason {
    FlagOff,
    AccessRevoked,
    NotEntitled,
    ConsentInvalid,
    BaseIncompatible,
    PolicyBlocked,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::FlagOff => serializer.serialize_str("flag_off"),
            Self::AccessRevoked => serializer.serialize_str("access_revoked"),
            Self::NotEntitled => serializer.serialize_str("not_entitled"),
            Self::ConsentInvalid => serializer.serialize_str("consent_invalid"),
            Self::BaseIncompatible => serializer.serialize_str("base_incompatible"),
            Self::PolicyBlocked => serializer.serialize_str("policy_blocked"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "flag_off" => Ok(Self::FlagOff),
            "access_revoked" => Ok(Self::AccessRevoked),
            "not_entitled" => Ok(Self::NotEntitled),
            "consent_invalid" => Ok(Self::ConsentInvalid),
            "base_incompatible" => Ok(Self::BaseIncompatible),
            "policy_blocked" => Ok(Self::PolicyBlocked),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for WebsiteSdkDraftStatusResponseAttemptsItemStateExplanationReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FlagOff => write!(f, "flag_off"),
            Self::AccessRevoked => write!(f, "access_revoked"),
            Self::NotEntitled => write!(f, "not_entitled"),
            Self::ConsentInvalid => write!(f, "consent_invalid"),
            Self::BaseIncompatible => write!(f, "base_incompatible"),
            Self::PolicyBlocked => write!(f, "policy_blocked"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
