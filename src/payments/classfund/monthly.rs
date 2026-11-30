use crate::payments::classfund::Record;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Monthly {
    #[schema(value_type = String, format = DateTime)]
    pub date: DateTime<FixedOffset>,
    pub monthly_balance: f64,
    pub items: Vec<Record>,
}
