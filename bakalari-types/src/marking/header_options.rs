use crate::{common_types::StdType, marking::TypeOptions};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct HeaderOptions {
    pub mark_weight_options: Vec<StdType>,
    pub marking_type_options: TypeOptions,
}
