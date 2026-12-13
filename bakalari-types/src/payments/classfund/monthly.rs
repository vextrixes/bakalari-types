use crate::payments::classfund::Record;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Monthly {
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date: DateTime<FixedOffset>,
    pub monthly_balance: f64,
    pub items: Vec<Record>,
}
