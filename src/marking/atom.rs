use crate::common_types::StdType;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename = "PascalCase")]
pub struct Atom {
    pub id: String,
    pub disabled: bool,
    pub subject: StdType,
    pub name: Option<String>,
    pub disabled_text: Option<String>,
}
