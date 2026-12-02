use crate::payments::classfund::TeacherSummaryClass;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct TeacherSummary {
    pub teacher_name: Option<String>,
    pub allowed_classes: Option<Vec<TeacherSummaryClass>>,
}
