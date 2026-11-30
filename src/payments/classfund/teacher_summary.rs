use crate::payments::classfund::TeacherSummaryClass;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct TeacherSummary {
    pub teacher_name: Option<String>,
    pub allowed_classes: Option<Vec<TeacherSummaryClass>>,
}
