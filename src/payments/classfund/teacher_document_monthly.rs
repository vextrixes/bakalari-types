use crate::payments::classfund::TeacherDocumentsItem;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct TeacherDocumentsMonthly {
    #[schema(value_type = String, format = DateTime)]
    pub date: DateTime<FixedOffset>,
    pub monthly_balance: f64,
    pub items: Vec<TeacherDocumentsItem>,
}
