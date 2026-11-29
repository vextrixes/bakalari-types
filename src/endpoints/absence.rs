use crate::{
    absence::{AbsenceOverviewResponse, ExcuseAbsenceResponse, StudentTimetableAbsenceResponse},
    endpoints::macros::new_endpoint,
};
use std::marker::PhantomData;

new_endpoint!(
    GET_CAN_STUDENT_EXCUSE_ABSENCE_ENDPOINT,
    Get,
    "/api/3/absence/canexcuse/{studentId}",
    true,
    bool
);

new_endpoint!(
    GET_STUDENT_ABSENCE_ENDPOINT,
    Get,
    "/api/3/absence/student",
    true,
    AbsenceOverviewResponse
);

new_endpoint!(
    GET_STUDENT_TIMETABLE_WITH_ABSENCES_ENDPOINT,
    Get,
    "/api/3/timetable/student/{studentId}",
    true,
    StudentTimetableAbsenceResponse
);

new_endpoint!(
    PUT_EXCUSE_KOMENS_ABSENCE_ENDPOINT,
    Put,
    "/api/3/timetable/student/{studentId}",
    true,
    ExcuseAbsenceResponse,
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
