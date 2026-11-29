use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum Icon {
    Akademie,
    Ankety,
    Dokumenty,
    Druzina,
    Potvrzeni,
    VyukoveZdroje,
    WebovyModul,
}
