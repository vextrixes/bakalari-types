use crate::web_modules::{Icon, SubMenu};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct WebModule {
    pub icon_id: Icon,
    pub url: Option<String>,
    pub name: String,
    pub sub_menu: Option<Vec<SubMenu>>,
}
