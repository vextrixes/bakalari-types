use crate::{common_types::StdType, misc::AttachmentInfo};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Homework {
    #[serde(rename = "ID")]
    pub id: String,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date_start: DateTime<FixedOffset>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date_end: DateTime<FixedOffset>,
    pub content: String,
    pub notice: Option<String>,
    pub done: bool,
    pub closed: bool,
    pub electronic: bool, //check existance
    pub hour: i64,
    pub class: StdType,
    pub group: StdType,
    pub subject: StdType,
    pub teacher: StdType,
    pub attachments: Vec<AttachmentInfo>,
    pub finished: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Homeworks {
    pub homeworks: Vec<Homework>,
}
