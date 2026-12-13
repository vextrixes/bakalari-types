use crate::{
    subjects::Subject,
    substitutions::{ChangeDisplayType, ChangeLessonInfo},
    timetable::{AtomType, ChangeType},
};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Change {
    pub change_subject: Option<Subject>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub day: DateTime<FixedOffset>,
    pub hours: String,
    pub change_type: ChangeType,
    pub description: String,
    pub time: String,
    pub change_lesson_info: Option<ChangeLessonInfo>,
    pub change_display_type: Option<ChangeDisplayType>,
    pub atom_type: Option<AtomType>,
}
