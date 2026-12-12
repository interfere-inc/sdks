pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryIntegrationsAttioInstallationResponseProviderMetadata {
        QueryIntegrationsAttioInstallationResponseProviderMetadataZero(QueryIntegrationsAttioInstallationResponseProviderMetadataZero),

        QueryIntegrationsAttioInstallationResponseProviderMetadataAuthentication(QueryIntegrationsAttioInstallationResponseProviderMetadataAuthentication),

        QueryIntegrationsAttioInstallationResponseProviderMetadataTwo(QueryIntegrationsAttioInstallationResponseProviderMetadataTwo),

        QueryIntegrationsAttioInstallationResponseProviderMetadataThree(QueryIntegrationsAttioInstallationResponseProviderMetadataThree),

        QueryIntegrationsAttioInstallationResponseProviderMetadataAccountId(QueryIntegrationsAttioInstallationResponseProviderMetadataAccountId),

        QueryIntegrationsAttioInstallationResponseProviderMetadataSlug(QueryIntegrationsAttioInstallationResponseProviderMetadataSlug),

        QueryIntegrationsAttioInstallationResponseProviderMetadataEmail(QueryIntegrationsAttioInstallationResponseProviderMetadataEmail),

        QueryIntegrationsAttioInstallationResponseProviderMetadataAssetsOnlyWorkers(QueryIntegrationsAttioInstallationResponseProviderMetadataAssetsOnlyWorkers),

        QueryIntegrationsAttioInstallationResponseProviderMetadataChatRouting(QueryIntegrationsAttioInstallationResponseProviderMetadataChatRouting),

        QueryIntegrationsAttioInstallationResponseProviderMetadataNine(QueryIntegrationsAttioInstallationResponseProviderMetadataNine),

        QueryIntegrationsAttioInstallationResponseProviderMetadataWorkspaceLogoUrl(QueryIntegrationsAttioInstallationResponseProviderMetadataWorkspaceLogoUrl),

        QueryIntegrationsAttioInstallationResponseProviderMetadataHubDomain(QueryIntegrationsAttioInstallationResponseProviderMetadataHubDomain),

        QueryIntegrationsAttioInstallationResponseProviderMetadataOrganizationName(QueryIntegrationsAttioInstallationResponseProviderMetadataOrganizationName),

        QueryIntegrationsAttioInstallationResponseProviderMetadataAppUserId(QueryIntegrationsAttioInstallationResponseProviderMetadataAppUserId),
}

impl QueryIntegrationsAttioInstallationResponseProviderMetadata {
    pub fn is_query_integrations_attio_installation_response_provider_metadata_zero(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataZero(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_authentication(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAuthentication(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_two(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataTwo(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_three(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataThree(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_account_id(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAccountId(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_slug(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataSlug(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_email(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataEmail(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_assets_only_workers(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAssetsOnlyWorkers(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_chat_routing(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataChatRouting(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_nine(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataNine(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_workspace_logo_url(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataWorkspaceLogoUrl(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_hub_domain(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataHubDomain(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_organization_name(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataOrganizationName(_))
    }

    pub fn is_query_integrations_attio_installation_response_provider_metadata_app_user_id(&self) -> bool {
        matches!(self, Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAppUserId(_))
    }


    pub fn as_query_integrations_attio_installation_response_provider_metadata_zero(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataZero> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_zero(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataZero> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_authentication(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataAuthentication> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAuthentication(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_authentication(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataAuthentication> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAuthentication(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_two(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataTwo> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_two(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataTwo> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_three(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataThree> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_three(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataThree> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_account_id(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataAccountId> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAccountId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_account_id(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataAccountId> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAccountId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_slug(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataSlug> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataSlug(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_slug(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataSlug> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataSlug(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_email(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataEmail> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataEmail(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_email(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataEmail> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataEmail(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_assets_only_workers(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataAssetsOnlyWorkers> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAssetsOnlyWorkers(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_assets_only_workers(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataAssetsOnlyWorkers> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAssetsOnlyWorkers(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_chat_routing(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataChatRouting> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataChatRouting(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_chat_routing(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataChatRouting> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataChatRouting(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_nine(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataNine> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataNine(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_nine(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataNine> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataNine(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_workspace_logo_url(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataWorkspaceLogoUrl> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataWorkspaceLogoUrl(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_workspace_logo_url(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataWorkspaceLogoUrl> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataWorkspaceLogoUrl(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_hub_domain(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataHubDomain> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataHubDomain(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_hub_domain(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataHubDomain> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataHubDomain(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_organization_name(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataOrganizationName> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataOrganizationName(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_organization_name(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataOrganizationName> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataOrganizationName(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_integrations_attio_installation_response_provider_metadata_app_user_id(&self) -> Option<&QueryIntegrationsAttioInstallationResponseProviderMetadataAppUserId> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAppUserId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_integrations_attio_installation_response_provider_metadata_app_user_id(self) -> Option<QueryIntegrationsAttioInstallationResponseProviderMetadataAppUserId> {
        match self {
                    Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAppUserId(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryIntegrationsAttioInstallationResponseProviderMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAuthentication(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataTwo(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAccountId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataSlug(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataEmail(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAssetsOnlyWorkers(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataChatRouting(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataNine(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataWorkspaceLogoUrl(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataHubDomain(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataOrganizationName(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryIntegrationsAttioInstallationResponseProviderMetadataAppUserId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
