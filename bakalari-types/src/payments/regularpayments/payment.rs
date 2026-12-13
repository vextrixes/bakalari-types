use crate::payments::regularpayments::PaymentStatus;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Payment {
    pub payment_id: i64,
    pub title: Option<String>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub due_date: DateTime<FixedOffset>,
    pub amount: f64,
    pub status: PaymentStatus,
    pub original_amount: f64,
}
