use crate::{
    classbook::{GroupInfo, LessonTag, Level},
    common_types::StdTypeAbbrevNullable,
};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Record {
    pub id: String,
    pub lesson_id: String,
    pub tags: Vec<LessonTag>,
    pub hour_id: i64,
    pub groups: Vec<GroupInfo>,
    pub editable_groups: Vec<String>,
    pub start: i64,
    pub duration: i64,
    pub label: Option<String>,
    pub notice: Option<String>,
    pub private_notice: Option<String>,
    pub theme: Option<String>,
    pub week_theme: Option<String>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date: DateTime<FixedOffset>,
    pub hour_caption: Option<String>,
    pub subject: Option<StdTypeAbbrevNullable>,
    pub change_text: Option<String>,
    pub supervision: Option<StdTypeAbbrevNullable>,
    pub class_book_level: Level,
}
