use crate::payments::classfund::TeacherDocumentDetailStudent;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct TeacherDocumentDetail {
    pub title: Option<String>,
    pub amount: f64,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date: DateTime<FixedOffset>,
    pub student_count: i64,
    pub students: Option<Vec<TeacherDocumentDetailStudent>>,
}
