pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurface {
    #[serde(default)]
    pub name: String,
    /// Surface URL slug, using lowercase letters, numbers, and hyphens.
    #[serde(default)]
    pub slug: String,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurface {
    pub fn builder() -> QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurfaceBuilder {
        <QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurfaceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurfaceBuilder {
    name: Option<String>,
    slug: Option<String>,
}

impl QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurfaceBuilder {
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    pub fn slug(mut self, value: impl Into<String>) -> Self {
        self.slug = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurface`].
    /// This method will fail if any of the following fields are not set:
    /// - [`name`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurfaceBuilder::name)
    /// - [`slug`](QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurfaceBuilder::slug)
    pub fn build(self) -> Result<QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurface, BuildError> {
        Ok(QueryProblemsKanbanResponseItemTimelineEventsItemContentEvidenceGapEvidenceGapSurface {
            name: self.name.ok_or_else(|| BuildError::missing_field("name"))?,
            slug: self.slug.ok_or_else(|| BuildError::missing_field("slug"))?,
        })
    }
}
