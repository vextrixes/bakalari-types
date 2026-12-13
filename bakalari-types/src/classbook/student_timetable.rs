use crate::classbook::TimetableHour;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct StudentTimetable {
    pub id: String,
    pub abbrev: Option<String>,
    pub name: String,
    pub hours: Vec<TimetableHour>,
}
