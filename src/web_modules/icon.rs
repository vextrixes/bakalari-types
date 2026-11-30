use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, Default)]
#[serde(rename_all = "camelCase")]
pub enum Icon {
    Akademie,
    Ankety,
    Dokumenty,
    Druzina,
    Potvrzeni,
    VyukoveZdroje,
    #[default]
    WebovyModul,
}
