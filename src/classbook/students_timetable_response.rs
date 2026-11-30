use crate::classbook::StudentTimetable;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct StudentsTimetableResponse {
    pub student_timetables: Vec<StudentTimetable>,
}
