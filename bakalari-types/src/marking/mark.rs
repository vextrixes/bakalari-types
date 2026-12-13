use crate::marks::ConfirmationStatus;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Mark {
    pub id: String,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub edit_date: DateTime<FixedOffset>,
    pub read_only: bool,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub mark_date: DateTime<FixedOffset>,
    pub header_id: String,
    pub mark_value: String,
    pub student_id: String,
    pub read_only_description: Option<String>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub publish_date: Option<DateTime<FixedOffset>>,
    pub teacher_id: Option<String>,
    pub mark_confirmation_state: Option<ConfirmationStatus>,
    pub theme: Option<String>,
    pub verbal_evaluation: Option<String>,
    pub internal_note: Option<String>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub confirmed_when: Option<DateTime<FixedOffset>>,
    pub confirmed_by: Option<String>,
}
