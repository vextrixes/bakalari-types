use crate::classbook::Hour;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename = "PascalCase")]
pub struct AbsenceRecordResult {
    pub absences: Vec<AbsenceRecordResult>,
    pub hours: Vec<Hour>,
}
