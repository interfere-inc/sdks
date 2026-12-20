pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum UninstallIntegrationRequestConnectionId {
        UninstallIntegrationRequestConnectionIdZero(UninstallIntegrationRequestConnectionIdZero),

        UninstallIntegrationRequestConnectionIdOne(UninstallIntegrationRequestConnectionIdOne),
}

impl UninstallIntegrationRequestConnectionId {
    pub fn is_uninstall_integration_request_connection_id_zero(&self) -> bool {
        matches!(self, Self::UninstallIntegrationRequestConnectionIdZero(_))
    }

    pub fn is_uninstall_integration_request_connection_id_one(&self) -> bool {
        matches!(self, Self::UninstallIntegrationRequestConnectionIdOne(_))
    }


    pub fn as_uninstall_integration_request_connection_id_zero(&self) -> Option<&UninstallIntegrationRequestConnectionIdZero> {
        match self {
                    Self::UninstallIntegrationRequestConnectionIdZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_uninstall_integration_request_connection_id_zero(self) -> Option<UninstallIntegrationRequestConnectionIdZero> {
        match self {
                    Self::UninstallIntegrationRequestConnectionIdZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_uninstall_integration_request_connection_id_one(&self) -> Option<&UninstallIntegrationRequestConnectionIdOne> {
        match self {
                    Self::UninstallIntegrationRequestConnectionIdOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_uninstall_integration_request_connection_id_one(self) -> Option<UninstallIntegrationRequestConnectionIdOne> {
        match self {
                    Self::UninstallIntegrationRequestConnectionIdOne(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for UninstallIntegrationRequestConnectionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UninstallIntegrationRequestConnectionIdZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::UninstallIntegrationRequestConnectionIdOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
