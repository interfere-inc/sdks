pub use crate::prelude::*;
#[allow(unused_imports)]
use super::*;

#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProblemQuestionsResponseQuestionsItemRatingReasonsItem {
    CannotProvide,
    NotRelevant,
    AskedTooLate,
    UnclearQuestion,
    /// This variant is used for forward compatibility.
    /// If the server sends a value not recognized by the current SDK version,
    /// it will be captured here with the raw string value.
    __Unknown(String),
}
impl Serialize for ProblemQuestionsResponseQuestionsItemRatingReasonsItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::CannotProvide => serializer.serialize_str("cannot_provide"),
            Self::NotRelevant => serializer.serialize_str("not_relevant"),
            Self::AskedTooLate => serializer.serialize_str("asked_too_late"),
            Self::UnclearQuestion => serializer.serialize_str("unclear_question"),
            Self::__Unknown(val) => serializer.serialize_str(val),
        }
    }
}

impl<'de> Deserialize<'de> for ProblemQuestionsResponseQuestionsItemRatingReasonsItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        match value.as_str() {
            "cannot_provide" => Ok(Self::CannotProvide),
            "not_relevant" => Ok(Self::NotRelevant),
            "asked_too_late" => Ok(Self::AskedTooLate),
            "unclear_question" => Ok(Self::UnclearQuestion),
            _ => Ok(Self::__Unknown(value)),
        }
    }
}

impl fmt::Display for ProblemQuestionsResponseQuestionsItemRatingReasonsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CannotProvide => write!(f, "cannot_provide"),
            Self::NotRelevant => write!(f, "not_relevant"),
            Self::AskedTooLate => write!(f, "asked_too_late"),
            Self::UnclearQuestion => write!(f, "unclear_question"),
            Self::__Unknown(val) => write!(f, "{}", val),
        }
    }
}
