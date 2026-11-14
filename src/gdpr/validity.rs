use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum Validity {
    EndOfStudy,
    EndOfStudyPlusYears,
    ToAppeal,
    Unknown,
    Validity,
}
