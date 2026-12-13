use crate::{absence::Record, timetable::Hour};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct ExcuseAbsenceResponse {
    pub absences: Vec<Record>,
    pub hours: Vec<Hour>,
}
