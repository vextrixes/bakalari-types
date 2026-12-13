use crate::substitutions::Change;
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Substitutions {
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub from: DateTime<FixedOffset>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub to: DateTime<FixedOffset>,
    pub changes: Vec<Change>,
}
