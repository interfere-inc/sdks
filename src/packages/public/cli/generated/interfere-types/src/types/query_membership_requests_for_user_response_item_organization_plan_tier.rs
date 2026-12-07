pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryMembershipRequestsForUserResponseItemOrganizationPlanTier {
    Starter,
    Pro,
    Business,
    Team,
    Enterprise,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryMembershipRequestsForUserResponseItemOrganizationPlanTier {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Starter => serializer.serialize_str("starter"),
            Self::Pro => serializer.serialize_str("pro"),
            Self::Business => serializer.serialize_str("business"),
            Self::Team => serializer.serialize_str("team"),
            Self::Enterprise => serializer.serialize_str("enterprise"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryMembershipRequestsForUserResponseItemOrganizationPlanTier {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "starter" => Ok(Self::Starter),
            "pro" => Ok(Self::Pro),
            "business" => Ok(Self::Business),
            "team" => Ok(Self::Team),
            "enterprise" => Ok(Self::Enterprise),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryMembershipRequestsForUserResponseItemOrganizationPlanTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Starter => write!(f, "starter"),
            Self::Pro => write!(f, "pro"),
            Self::Business => write!(f, "business"),
            Self::Team => write!(f, "team"),
            Self::Enterprise => write!(f, "enterprise"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
