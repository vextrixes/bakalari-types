use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub enum PrescriptionState {
    Paid,
    PaidNotActive,
    #[serde(rename = "unknown")]
    Unknown,
    #[default]
    Unpaid,
    UnpaidNotActive,
}
