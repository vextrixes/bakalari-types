use crate::classbook::{Absence, Hour};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename = "PascalCase")]
pub struct AbsenceRecordResult {
    pub absences: Vec<Absence>, //TODO: unsure of type
    pub hours: Vec<Hour>,
}
