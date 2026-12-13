use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "camelCase")]
pub enum Validity {
    #[default]
    EndOfStudy,
    EndOfStudyPlusYears,
    ToAppeal,
    Unknown,
    Validity,
}
