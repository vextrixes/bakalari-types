use crate::classbook::{Absence, Hour};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct AbsenceRecordResult {
    pub absences: Vec<Absence>, //TODO: unsure of type
    pub hours: Vec<Hour>,
}
