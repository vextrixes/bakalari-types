use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct LessonPast {
    pub lesson_id: String,
    pub last_theme: Option<String>,
    pub next_label: Option<String>,
}
