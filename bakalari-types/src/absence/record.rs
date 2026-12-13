use crate::absence::AbsentType;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Record {
    pub minutes: i64,
    pub absent_type: AbsentType,
    pub hour_id: Option<String>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date: DateTime<FixedOffset>,
    pub start: i64,
    pub duration: i64,
    pub absent_kind_id: Option<String>,
    pub notice: Option<String>,
    pub student_id: Option<String>,
    pub apology_id: Option<String>,
}
