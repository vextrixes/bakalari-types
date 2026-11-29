use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename = "PascalCase")]
pub struct TypeOptions {
    pub points: bool,
    pub percentage: bool,
}
