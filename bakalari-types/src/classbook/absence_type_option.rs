use crate::{absence::AbsentType, common_types::StdTypeAbbrevNullable};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct AbsenceTypeOption {
    pub absent_type: AbsentType,
    pub absent_kind_enabled: bool,
    pub absent_kind_required: bool,
    pub absent_note_enabled: bool,
    pub next_absent_type: AbsentType,
    pub absent_kinds: Vec<StdTypeAbbrevNullable>,
}
