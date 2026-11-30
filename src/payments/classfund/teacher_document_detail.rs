use crate::payments::classfund::TeacherDocumentDetailStudent;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct TeacherDocumentDetail {
    pub title: Option<String>,
    pub amount: f64,
    #[schema(value_type = String, format = DateTime)]
    pub date: DateTime<FixedOffset>,
    pub student_count: i64,
    pub students: Option<Vec<TeacherDocumentDetailStudent>>,
}
