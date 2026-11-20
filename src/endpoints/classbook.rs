use crate::{
    classbook::{
        AbsenceRecordResult, AbsenceResponse, Entries, LessonPast, LessonTag, SaveAbsenceRequest,
        SaveRecordRequest, StudentsTimetableResponse,
    },
    endpoints::macros::new_endpoint,
};
use std::marker::PhantomData;

new_endpoint!(
    POST_EDIT_CLASSBOOK_ENDPOINT,
    Post,
    "/api/3/classbook/{recordId}",
    true,
    (),
    SaveRecordRequest
);

new_endpoint!(
    GET_PREVIOUS_LESSON_INFO_CLASSBOOK_ENDPOINT,
    Get,
    "/api/3/lesson/{lessonId}/past",
    true,
    LessonPast
);

new_endpoint!(
    GET_LESSON_TAGS_CLASSBOOK_ENDPOINT,
    Get,
    "/api/3/classbook/lessonTags",
    true,
    Vec<LessonTag>
);

new_endpoint!(
    GET_CLASSBOOK_ABSENCE_ENDPOINT,
    Get,
    "/api/3/lesson/{lessonId}/absence",
    true,
    AbsenceResponse
);

new_endpoint!(
    GET_CLASSBOOK_ENDPOINT,
    Get,
    "/api/3/classbook",
    true,
    Entries
);

new_endpoint!(
    GET_CLASSBOOK_STUDENT_TIMETABLE_ENDPOINT,
    Get,
    "/api/3/lesson/{lessonId}/studentsTimetable",
    true,
    StudentsTimetableResponse
);

new_endpoint!(
    PUT_CLASSBOOK_ABSENCE_ENDPOINT,
    Put,
    "/api/3/lesson/{lessonId}/absence",
    true,
    AbsenceRecordResult,
    Vec<SaveAbsenceRequest>
);
