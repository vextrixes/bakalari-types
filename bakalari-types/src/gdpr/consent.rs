use crate::{
    gdpr::{ConsentRights, ConsentState, Validity},
    user::UserType,
};
use chrono::{DateTime, FixedOffset};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Consent {
    pub id: i64,
    pub person_type: UserType,
    pub person_id: String,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub created: DateTime<FixedOffset>,
    pub validity: Validity,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub valid_from: DateTime<FixedOffset>,
    pub state: ConsentState,
    pub title: Option<String>,
    pub personal_data: Option<String>,
    pub usage_purpose: Option<String>,
    #[cfg_attr(feature = "OpenAPI", schema(value_type = String, format = DateTime))]
    pub valid_to: Option<DateTime<FixedOffset>>,
    pub valid_years: Option<i64>,
    pub rights: Option<ConsentRights>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub struct Consents {
    pub person_consents: Vec<Consent>,
}
