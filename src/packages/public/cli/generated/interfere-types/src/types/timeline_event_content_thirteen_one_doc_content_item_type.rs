pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct TimelineEventContentThirteenOneDocContentItemType {
    #[serde(default)]
    pub attrs: TimelineEventContentThirteenOneDocContentItemTypeAttrs,
    pub r#type: TimelineEventContentThirteenOneDocContentItemTypeType,
}

impl TimelineEventContentThirteenOneDocContentItemType {
    pub fn builder() -> TimelineEventContentThirteenOneDocContentItemTypeBuilder {
        <TimelineEventContentThirteenOneDocContentItemTypeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TimelineEventContentThirteenOneDocContentItemTypeBuilder {
    attrs: Option<TimelineEventContentThirteenOneDocContentItemTypeAttrs>,
    r#type: Option<TimelineEventContentThirteenOneDocContentItemTypeType>,
}

impl TimelineEventContentThirteenOneDocContentItemTypeBuilder {
    pub fn attrs(mut self, value: TimelineEventContentThirteenOneDocContentItemTypeAttrs) -> Self {
        self.attrs = Some(value);
        self
    }

    pub fn r#type(mut self, value: TimelineEventContentThirteenOneDocContentItemTypeType) -> Self {
        self.r#type = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TimelineEventContentThirteenOneDocContentItemType`].
    /// This method will fail if any of the following fields are not set:
    /// - [`attrs`](TimelineEventContentThirteenOneDocContentItemTypeBuilder::attrs)
    /// - [`r#type`](TimelineEventContentThirteenOneDocContentItemTypeBuilder::r#type)
    pub fn build(self) -> Result<TimelineEventContentThirteenOneDocContentItemType, BuildError> {
        Ok(TimelineEventContentThirteenOneDocContentItemType {
            attrs: self.attrs.ok_or_else(|| BuildError::missing_field("attrs"))?,
            r#type: self.r#type.ok_or_else(|| BuildError::missing_field("r#type"))?,
        })
    }
}
