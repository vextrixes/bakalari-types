use crate::web_modules::{Dashboard, WebModule};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct WebModulesResponse {
    pub web_modules: Vec<WebModule>,
    pub dashboard: Dashboard,
}
