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
