use crate::{common_types::StdType, teaching::Theme};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Teaching {
    pub subject: StdType,
    pub themes: Vec<Theme>,
}
