use crate::substitutions::Change;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Substitutions {
    #[schema(value_type = String, format = DateTime)]
    pub from: DateTime<FixedOffset>,
    #[schema(value_type = String, format = DateTime)]
    pub to: DateTime<FixedOffset>,
    pub changes: Vec<Change>,
}
