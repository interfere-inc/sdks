pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum QueryProblemsKanbanResponseItemTimelineEventsItemContent {
        QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKind(QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKind),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGap(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGap),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupId(QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupId),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory(QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentFour(QueryProblemsKanbanResponseItemTimelineEventsItemContentFour),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription(QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection(QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId(QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentAction(QueryProblemsKanbanResponseItemTimelineEventsItemContentAction),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentChart(QueryProblemsKanbanResponseItemTimelineEventsItemContentChart),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority(QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven(QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve(QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen(QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen(QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal(QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal),

        QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle(QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle),
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContent {
    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_action_kind(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKind(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGap(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_new_assignee_group_id(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupId(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_category(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_four(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFour(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_description(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_correction(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_attempt_id(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_action(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentAction(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_chart(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChart(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_priority(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_eleven(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_twelve(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_thirteen(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_fourteen(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_dismissal(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal(_))
    }

    pub fn is_query_problems_kanban_response_item_timeline_events_item_content_title(&self) -> bool {
        matches!(self, Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle(_))
    }


    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_action_kind(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKind> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKind(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_action_kind(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKind> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKind(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGap> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGap(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_evidence_gap(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGap> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGap(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_new_assignee_group_id(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_new_assignee_group_id(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_category(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_category(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_four(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentFour> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFour(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_four(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFour> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFour(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_description(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_description(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_correction(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_correction(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_attempt_id(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_attempt_id(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_action(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentAction> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentAction(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_action(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentAction> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentAction(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_chart(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentChart> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChart(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_chart(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentChart> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChart(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_priority(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_priority(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_eleven(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_eleven(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_twelve(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_twelve(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_thirteen(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_thirteen(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_fourteen(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_fourteen(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_dismissal(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_dismissal(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal(value) => Some(value),
                    _ => None,
                }
    }

    pub fn as_query_problems_kanban_response_item_timeline_events_item_content_title(&self) -> Option<&QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle(value) => Some(value),
                    _ => None,
                }
    }

    pub fn into_query_problems_kanban_response_item_timeline_events_item_content_title(self) -> Option<QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle> {
        match self {
                    Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle(value) => Some(value),
                    _ => None,
                }
    }
}

impl fmt::Display for QueryProblemsKanbanResponseItemTimelineEventsItemContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentActionKind(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGap(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentNewAssigneeGroupId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentCategory(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFour(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDescription(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentCorrection(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentAttemptId(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentAction(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentChart(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentPriority(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentEleven(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTwelve(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentThirteen(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentFourteen(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentDismissal(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
            Self::QueryProblemsKanbanResponseItemTimelineEventsItemContentTitle(value) => write!(f, "{}", serde_json::to_string(value).unwrap_or_else(|_| format!("{:?}", value))),
        }
    }
}
