use crate::absence::AbsentType;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct SaveAbsenceRequest {
    pub notice: Option<String>,
    pub absent_kind_id: Option<String>,
    pub student_id: String,
    pub minutes: i64,
    pub absent_type: AbsentType,
    pub hour_id: String,
    pub start: i64,
    pub duration: i64,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date: NaiveDateTime, //Wierd idk why
}
