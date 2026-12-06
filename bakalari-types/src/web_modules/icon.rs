use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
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
