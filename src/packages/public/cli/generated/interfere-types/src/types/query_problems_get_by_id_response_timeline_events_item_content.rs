pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsGetByIdResponseTimelineEventsItemContent {
        QueryProblemsGetByIdResponseTimelineEventsItemContentActionKind(QueryProblemsGetByIdResponseTimelineEventsItemContentActionKind),

        QueryProblemsGetByIdResponseTimelineEventsItemContentEvidenceGap(QueryProblemsGetByIdResponseTimelineEventsItemContentEvidenceGap),

        QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupId(QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupId),

        QueryProblemsGetByIdResponseTimelineEventsItemContentCategory(QueryProblemsGetByIdResponseTimelineEventsItemContentCategory),

        QueryProblemsGetByIdResponseTimelineEventsItemContentFour(QueryProblemsGetByIdResponseTimelineEventsItemContentFour),

        QueryProblemsGetByIdResponseTimelineEventsItemContentDescription(QueryProblemsGetByIdResponseTimelineEventsItemContentDescription),

        QueryProblemsGetByIdResponseTimelineEventsItemContentCorrection(QueryProblemsGetByIdResponseTimelineEventsItemContentCorrection),

        QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId(QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId),

        QueryProblemsGetByIdResponseTimelineEventsItemContentAction(QueryProblemsGetByIdResponseTimelineEventsItemContentAction),

        QueryProblemsGetByIdResponseTimelineEventsItemContentChart(QueryProblemsGetByIdResponseTimelineEventsItemContentChart),

        QueryProblemsGetByIdResponseTimelineEventsItemContentPriority(QueryProblemsGetByIdResponseTimelineEventsItemContentPriority),

        QueryProblemsGetByIdResponseTimelineEventsItemContentEleven(QueryProblemsGetByIdResponseTimelineEventsItemContentEleven),

        QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve(QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve),

        QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen(QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen),

        QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen(QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen),

        QueryProblemsGetByIdResponseTimelineEventsItemContentDismissal(QueryProblemsGetByIdResponseTimelineEventsItemContentDismissal),

        QueryProblemsGetByIdResponseTimelineEventsItemContentTitle(QueryProblemsGetByIdResponseTimelineEventsItemContentTitle),
}

impl QueryProblemsGetByIdResponseTimelineEventsItemContent {
    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_action_kind(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentActionKind(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_evidence_gap(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentEvidenceGap(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_new_assignee_group_id(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupId(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_category(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentCategory(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_four(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentFour(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_description(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentDescription(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_correction(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentCorrection(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_attempt_id(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_action(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentAction(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_chart(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentChart(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_priority(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentPriority(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_eleven(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentEleven(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_twelve(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_thirteen(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_fourteen(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_dismissal(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentDismissal(_))
    }

    pub fn is_query_problems_get_by_id_response_timeline_events_item_content_title(&self) -> bool {
        matches!(self, Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTitle(_))
    }


    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_action_kind(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentActionKind> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentActionKind(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_action_kind(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentActionKind> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentActionKind(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_evidence_gap(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentEvidenceGap> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentEvidenceGap(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_evidence_gap(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentEvidenceGap> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentEvidenceGap(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_new_assignee_group_id(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupId> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_new_assignee_group_id(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupId> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_category(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentCategory> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentCategory(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_category(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentCategory> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentCategory(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_four(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentFour> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentFour(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_four(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentFour> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentFour(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_description(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentDescription> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentDescription(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_description(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentDescription> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentDescription(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_correction(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentCorrection> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentCorrection(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_correction(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentCorrection> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentCorrection(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_attempt_id(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_attempt_id(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_action(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentAction> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentAction(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_action(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentAction> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentAction(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_chart(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentChart> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentChart(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_chart(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentChart> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentChart(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_priority(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentPriority> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentPriority(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_priority(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentPriority> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentPriority(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_eleven(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentEleven> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentEleven(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_eleven(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentEleven> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentEleven(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_twelve(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_twelve(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_thirteen(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_thirteen(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_fourteen(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_fourteen(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_dismissal(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentDismissal> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentDismissal(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_dismissal(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentDismissal> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentDismissal(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_get_by_id_response_timeline_events_item_content_title(&self) -> Option<&QueryProblemsGetByIdResponseTimelineEventsItemContentTitle> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTitle(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_get_by_id_response_timeline_events_item_content_title(self) -> Option<QueryProblemsGetByIdResponseTimelineEventsItemContentTitle> {
        match self {
                    Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTitle(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsGetByIdResponseTimelineEventsItemContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentActionKind(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentEvidenceGap(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentNewAssigneeGroupId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentCategory(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentFour(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentDescription(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentCorrection(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentAttemptId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentAction(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentChart(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentPriority(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentEleven(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTwelve(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentThirteen(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentFourteen(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentDismissal(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsGetByIdResponseTimelineEventsItemContentTitle(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
