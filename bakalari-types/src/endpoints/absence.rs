use crate::endpoints::macros::new_endpoint;

new_endpoint!(
    get_can_student_excuse_absence,
    Get,
    "/api/3/absence/canexcuse/{studentId}",
    true,
    bool
);

new_endpoint!(
    get_student_absence,
    Get,
    "/api/3/absence/student",
    true,
    crate::absence::AbsenceOverviewResponse
);

new_endpoint!(
    get_student_timetable_with_absences,
    Get,
    "/api/3/timetable/student/{studentId}",
    true,
    crate::absence::StudentTimetableAbsenceResponse
);

new_endpoint!(
    put_excuse_komens_absence,
    Put,
    "/api/3/timetable/student/{studentId}",
    true,
    crate::absence::ExcuseAbsenceResponse,
    () //TODO unknown behaviour (and request type) // probably absenceRecord or AbsenceRecordWithSubject
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::absence::{
        AbsenceOverviewResponse, ExcuseAbsenceResponse, StudentTimetableAbsenceResponse,
    };
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "/canexcuse/{studentId}",
        tag = "absence",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                content_type = "application/json",
                body = bool
            )
        ),
        params(
            (
                "studentId" = String,
                description = "Student Id"
            )
        )
    )
    ]
    fn get_can_student_excuse_absence_path() {}

    #[utoipa::path(
        get,
        path = "/student",
        tag = "absence",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                content_type = "application/json",
                body = AbsenceOverviewResponse
            )
        )
    )
    ]
    fn get_student_absence_path() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_student_absence_path, get_can_student_excuse_absence_path))]
    pub struct AbsenceApi; //api/3/absence

    #[utoipa::path(
        get,
        path = "/student/{studentId}",
        tag = "absence",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                content_type = "application/json",
                body = StudentTimetableAbsenceResponse
            )
        ),
        params(
            (
                "studentId" = String,
                description = "Student Id"
            )
        )
    )
    ]
    fn get_student_timetable_with_absences_path() {}

    #[utoipa::path(
        put,
        path = "/student/{studentId}",
        tag = "absence",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                content_type = "application/json",
                body = ExcuseAbsenceResponse
            )
        ),
        params(
            (
                "studentId" = String,
                description = "Student Id"
            )
        )
    )
    ]
    fn put_excuse_komens_absence_path() {}

    #[derive(OpenApi)]
    #[openapi(paths(
        get_student_timetable_with_absences_path,
        put_excuse_komens_absence_path
    ))]
    pub struct AbsenceTimetableApi; //api/3/timetable
}
