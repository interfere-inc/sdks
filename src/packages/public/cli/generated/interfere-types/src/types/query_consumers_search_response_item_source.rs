pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(untagged)]
pub enum QueryConsumersSearchResponseItemSource {
        QueryConsumersSearchResponseItemSourceZero(QueryConsumersSearchResponseItemSourceZero),

        QueryConsumersSearchResponseItemSourceOne(QueryConsumersSearchResponseItemSourceOne),

        QueryConsumersSearchResponseItemSourceTwo(QueryConsumersSearchResponseItemSourceTwo),

        QueryConsumersSearchResponseItemSourceThree(QueryConsumersSearchResponseItemSourceThree),
}

impl QueryConsumersSearchResponseItemSource {
    pub fn is_query_consumers_search_response_item_source_zero(&self) -> bool {
        matches!(self, Self::QueryConsumersSearchResponseItemSourceZero(_))
    }

    pub fn is_query_consumers_search_response_item_source_one(&self) -> bool {
        matches!(self, Self::QueryConsumersSearchResponseItemSourceOne(_))
    }

    pub fn is_query_consumers_search_response_item_source_two(&self) -> bool {
        matches!(self, Self::QueryConsumersSearchResponseItemSourceTwo(_))
    }

    pub fn is_query_consumers_search_response_item_source_three(&self) -> bool {
        matches!(self, Self::QueryConsumersSearchResponseItemSourceThree(_))
    }


    pub fn as_query_consumers_search_response_item_source_zero(&self) -> Option<&QueryConsumersSearchResponseItemSourceZero> {
        match self {
                    Self::QueryConsumersSearchResponseItemSourceZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_consumers_search_response_item_source_zero(self) -> Option<QueryConsumersSearchResponseItemSourceZero> {
        match self {
                    Self::QueryConsumersSearchResponseItemSourceZero(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_consumers_search_response_item_source_one(&self) -> Option<&QueryConsumersSearchResponseItemSourceOne> {
        match self {
                    Self::QueryConsumersSearchResponseItemSourceOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_consumers_search_response_item_source_one(self) -> Option<QueryConsumersSearchResponseItemSourceOne> {
        match self {
                    Self::QueryConsumersSearchResponseItemSourceOne(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_consumers_search_response_item_source_two(&self) -> Option<&QueryConsumersSearchResponseItemSourceTwo> {
        match self {
                    Self::QueryConsumersSearchResponseItemSourceTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_consumers_search_response_item_source_two(self) -> Option<QueryConsumersSearchResponseItemSourceTwo> {
        match self {
                    Self::QueryConsumersSearchResponseItemSourceTwo(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_consumers_search_response_item_source_three(&self) -> Option<&QueryConsumersSearchResponseItemSourceThree> {
        match self {
                    Self::QueryConsumersSearchResponseItemSourceThree(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_consumers_search_response_item_source_three(self) -> Option<QueryConsumersSearchResponseItemSourceThree> {
        match self {
                    Self::QueryConsumersSearchResponseItemSourceThree(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryConsumersSearchResponseItemSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryConsumersSearchResponseItemSourceZero(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryConsumersSearchResponseItemSourceOne(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryConsumersSearchResponseItemSourceTwo(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryConsumersSearchResponseItemSourceThree(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
