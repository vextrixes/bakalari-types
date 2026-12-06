use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename = "PascalCase")]
pub struct TypeOptions {
    pub points: bool,
    pub percentage: bool,
}
