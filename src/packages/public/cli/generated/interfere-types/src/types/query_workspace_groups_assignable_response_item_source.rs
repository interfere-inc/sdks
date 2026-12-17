pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum QueryWorkspaceGroupsAssignableResponseItemSource {
    GithubTeam,
    ScimGroup,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for QueryWorkspaceGroupsAssignableResponseItemSource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::GithubTeam => serializer.serialize_str("github_team"),
            Self::ScimGroup => serializer.serialize_str("scim_group"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for QueryWorkspaceGroupsAssignableResponseItemSource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "github_team" => Ok(Self::GithubTeam),
            "scim_group" => Ok(Self::ScimGroup),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for QueryWorkspaceGroupsAssignableResponseItemSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GithubTeam => write!(f, "github_team"),
            Self::ScimGroup => write!(f, "scim_group"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
