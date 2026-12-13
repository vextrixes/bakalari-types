use crate::{
    common_types::StdType,
    timetable::{AtomType, ChangeType},
};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Change {
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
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
