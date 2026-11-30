use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct ApiInfo {
    pub api_version: String,
    pub application_version: String,
    pub base_url: String,
}
