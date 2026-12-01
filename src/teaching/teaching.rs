use crate::{common_types::StdType, teaching::Theme};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Teaching {
    pub subject: StdType,
    pub themes: Vec<Theme>,
}
