use crate::{
    common_types::StdType,
    timetable::{AtomType, ChangeType},
};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Change {
    #[schema(value_type = String, format = DateTime)]
    pub day: DateTime<FixedOffset>,
    pub hours: String,
    pub changetype: ChangeType,
    pub description: String,
    pub time: String,
    pub change_subject: Option<StdType>,
    pub type_abbrev: Option<String>,
    pub type_name: Option<String>,
    pub atom_type: Option<AtomType>,
    pub start: Option<i64>,
    pub duration: Option<i64>,
}
