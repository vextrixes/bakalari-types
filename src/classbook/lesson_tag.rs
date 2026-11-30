use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct LessonTag {
    pub id: String,
    pub notice: String,
    pub abbreviation: Option<String>,
    pub title: Option<String>,
}
