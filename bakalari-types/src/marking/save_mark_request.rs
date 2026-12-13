use crate::marks::ConfirmationStatus;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct SaveMarkRequest {
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub mark_date: DateTime<FixedOffset>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub publish_date: Option<DateTime<FixedOffset>>,
    pub teacher_id: Option<String>, //check nullability
    pub header_id: String,
    pub mark_value: String,
    pub theme: Option<String>, //check nullability
    pub student_id: String,
    pub mark_confirmation_state: Option<ConfirmationStatus>, //check nullability
    pub verbal_evaluation: Option<String>,                   //check nullability
    pub internal_note: Option<String>,                       //check nullability
    pub id: String,
}
