use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(rename_all = "PascalCase")]
pub enum SchoolType {
    BasicArtSchool,
    BasicPracticalSchool,
    BasicSchool,
    BasicSpecialSchool,
    BoardingHouse,
    ChildrensHome,
    Club,
    Conservatory,
    EconomicSection,
    Gymnasium,
    HigerProfessionalSchool,
    Kindergarten,
    OtherSchool,
    #[default]
    OtherType,
    PracticalSchool,
    SchoolCanteen,
    SchoolClub,
    SchoolService,
    SecondarySchool,
    SecondaryVocationalSchool,
    SportGymnasium,
    SuperiorOrganization,
    TechnicalSchool,
    University,
    Unknown,
    VocationalSchool,
}
