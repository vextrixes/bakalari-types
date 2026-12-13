use crate::classbook::{GroupInfo, LessonTag, Level};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct SaveRecordRequest {
    pub id: String,
    pub lesson_id: String,
    pub class_book_level: Level,
    pub label: Option<String>,
    pub notice: Option<String>,
    pub private_notice: Option<String>,
    pub tags: Vec<LessonTag>,
    pub theme: Option<String>,
    pub week_theme: Option<String>,
    pub groups: Vec<GroupInfo>,
}
