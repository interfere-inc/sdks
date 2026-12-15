pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimelineEventContentThirteenCauseDocContentItemType {
    #[serde(default)]
    pub attrs: TimelineEventContentThirteenCauseDocContentItemTypeAttrs,
    pub r#type: TimelineEventContentThirteenCauseDocContentItemTypeType,
}

impl TimelineEventContentThirteenCauseDocContentItemType {
    pub fn builder() -> TimelineEventContentThirteenCauseDocContentItemTypeBuilder {
        <TimelineEventContentThirteenCauseDocContentItemTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenCauseDocContentItemTypeBuilder {
    attrs: Option<TimelineEventContentThirteenCauseDocContentItemTypeAttrs>,
    r#type: Option<TimelineEventContentThirteenCauseDocContentItemTypeType>,
}

impl TimelineEventContentThirteenCauseDocContentItemTypeBuilder {
    pub fn attrs(mut self, value: TimelineEventContentThirteenCauseDocContentItemTypeAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn r#type(mut self, value: TimelineEventContentThirteenCauseDocContentItemTypeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenCauseDocContentItemType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attrs`](TimelineEventContentThirteenCauseDocContentItemTypeBuilder::attrs)
    /// - [`r#type`](TimelineEventContentThirteenCauseDocContentItemTypeBuilder::r#type)
    pub fn build(self) -> Result<TimelineEventContentThirteenCauseDocContentItemType, BuildError> {
        Ok(TimelineEventContentThirteenCauseDocContentItemType {
            attrs: self.attrs.ok_or_else(|| BuildError::missing_field("attrs"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
