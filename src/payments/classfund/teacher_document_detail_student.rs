use crate::payments::PaymentsTeacherStudentStatus;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct TeacherDocumentDetailStudent {
    pub full_name_with_class: Option<String>,
    pub amount: f64,
    pub status: Option<PaymentsTeacherStudentStatus>,
}
