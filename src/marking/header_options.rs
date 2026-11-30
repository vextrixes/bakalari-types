use crate::{common_types::StdType, marking::TypeOptions};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename = "PascalCase")]
pub struct HeaderOptions {
    pub mark_weight_options: Vec<StdType>,
    pub marking_type_options: TypeOptions,
}
