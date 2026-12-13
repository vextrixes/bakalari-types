use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct SubstitutionCycles {
    pub cycles_info: Option<Vec<DayCycleInfo>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct DayCycleInfo {
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub date: DateTime<FixedOffset>,
    pub code: Option<String>,
    pub abbrev: Option<String>,
    pub name: Option<String>,
}
