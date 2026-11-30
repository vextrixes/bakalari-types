use crate::{subjects::Subject, teaching::Theme};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Teaching {
    pub subject: Subject,
    pub themes: Vec<Theme>,
}
