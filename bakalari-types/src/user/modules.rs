use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
#[serde(tag = "Module")]
pub enum Module {
    #[serde(rename_all = "PascalCase")]
    Absence { rights: Vec<AbsenceRights> },
    #[serde(rename_all = "PascalCase")]
    AccessSystem { rights: Vec<AccessSystemRights> },
    #[serde(rename_all = "PascalCase")]
    Application { rights: Vec<ApplicationRights> },
    #[serde(rename_all = "PascalCase")]
    Campaign { rights: Vec<CampaignRights> },
    #[serde(rename_all = "PascalCase")]
    Classbook { rights: Vec<ClassbookRights> },
    #[serde(rename_all = "PascalCase")]
    Emergency { rights: Vec<EmergencyRights> },
    #[serde(rename_all = "PascalCase")]
    Events { rights: Vec<EventsRights> },
    #[serde(rename_all = "PascalCase")]
    Gdpr { rights: Vec<GdprRights> },
    #[serde(rename_all = "PascalCase")]
    Homeworks { rights: Vec<HomeworksRights> },
    #[serde(rename_all = "PascalCase")]
    Komens { rights: Vec<KomensRights> },
    #[serde(rename_all = "PascalCase")]
    Marking { rights: Vec<MarkingRights> },
    #[serde(rename_all = "PascalCase")]
    Marks { rights: Vec<MarksRights> },
    #[serde(rename_all = "PascalCase")]
    Payments { rights: Vec<PaymentsRights> },
    #[serde(rename_all = "PascalCase")]
    Semester { rights: Vec<SemesterRights> },
    #[serde(rename_all = "PascalCase")]
    Subjects { rights: Vec<SubjectsRights> },
    #[serde(rename_all = "PascalCase")]
    Substitutions { rights: Vec<SubstitutionsRights> },
    #[serde(rename_all = "PascalCase")]
    Teaching { rights: Vec<TeachingRights> },
    #[serde(rename_all = "PascalCase")]
    Timetable { rights: Vec<TimetableRights> },
    #[serde(rename_all = "PascalCase")]
    Unknown { rights: Vec<UnknownRights> },
    #[serde(rename_all = "PascalCase")]
    UserAccount { rights: Vec<UserAccountRights> },
    #[serde(rename_all = "PascalCase")]
    WebBased { rights: Vec<WebBasedRights> },
}

impl Default for Module {
    fn default() -> Self {
        Self::Unknown {
            rights: Default::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum AbsenceRights {
    #[default]
    ShowAbsence,
    ShowAbsencePercentage,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum AccessSystemRights {
    #[default]
    CanShowStudentPresentAtSchool,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum ApplicationRights {
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum CampaignRights {
    #[default]
    ShowCampaign,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum ClassbookRights {
    CanExcuseAbsence,
    EditClassBook,
    #[default]
    ShowClassBook,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum EmergencyRights {
    #[default]
    CanAccessEmergency,
    CanBeEmergencyParticipant,
    CanManageEmergencies,
    CanOverseeEmergencyParticipants,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum EventsRights {
    #[default]
    ShowEvents,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum GdprRights {
    ShowChildConsents,
    ShowCommissioners,
    #[default]
    ShowOwnConsents,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum HomeworksRights {
    #[default]
    ShowHomeworks,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum KomensRights {
    SendAttachments,
    SendMessageAsDirector,
    #[default]
    SendMessages,
    ShowApologyMessages,
    ShowNoticeBoardMessages,
    ShowRatingDetails,
    ShowRatingMessage,
    ShowReceivedMessages,
    ShowSentMessages,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum MarkingRights {
    EditMarks,
    #[default]
    ShowMarking,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum MarksRights {
    CanConfirmClassification,
    PredictMarks,
    ShowFinalMarks,
    ShowManners,
    #[default]
    ShowMarks,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum PaymentsRights {
    #[default]
    ClassFundEnabled,
    ClassFundPaymentsEnabled,
    RegularPaymentsEnabled,
    ShowClassFundDetails,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum SemesterRights {
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum SubjectsRights {
    ShowSubjectThemes,
    #[default]
    ShowSubjects,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum SubstitutionsRights {
    #[default]
    ShowSubstitutions,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum TeachingRights {
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum TimetableRights {
    #[default]
    ShowTimetable,
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum UnknownRights {
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum UserAccountRights {
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Copy)]
#[cfg_attr(feature = "OpenAPI", derive(utoipa::ToSchema))]
pub enum WebBasedRights {
    #[default]
    #[serde(other)]
    Unknown,
}
