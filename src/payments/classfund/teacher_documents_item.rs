use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct TeacherDocumentsItem {
    pub id: i64,
    pub title: Option<String>,
    #[schema(value_type = String, format = DateTime)]
    pub date: DateTime<FixedOffset>,
    pub total_amount: f64,
    pub amount_per_student: f64,
    pub student_count: i64,
}
