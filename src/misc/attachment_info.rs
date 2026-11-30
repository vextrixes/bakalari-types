use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct AttachmentInfo {
    pub id: String,
    pub name: String,
    pub r#type: String,
    pub size: u64,
}
