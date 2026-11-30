use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "snake_case")]
pub struct LoginSuccess {
    #[serde(rename = "bak:UserId")]
    pub user_id: String,
    pub access_token: String,
    pub token_type: TokenType,
    pub expires_in: i64,
    pub refresh_token: String,
    #[serde(rename = "bak:ApiVersion")]
    pub api_version: String,
    #[serde(rename = "bak:AppVersion")]
    pub app_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)] // TODO: evaluate removing or changing debug here
#[serde(rename_all = "snake_case")]
pub struct LoginRequest {
    pub client_id: String,
    pub grant_type: String,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "snake_case")]
pub enum TokenType {
    #[default]
    Bearer,
}
