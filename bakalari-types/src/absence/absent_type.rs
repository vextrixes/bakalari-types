use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub enum AbsentType {
    Absent,
    AbsentLate,
    AbsentMiss,
    AbsentOk,
    AbsentSchool,
    AbsentSoon,
    DistanceTeaching,
    #[default]
    NoAbsent,
}
