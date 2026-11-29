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

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::classbook::{
        AbsenceRecordResult, AbsenceResponse, Entries, LessonPast, LessonTag, SaveAbsenceRequest,
        SaveRecordRequest, StudentsTimetableResponse,
    };
    use utoipa::OpenApi;

    #[utoipa::path(
        post,
        path = "/classbook/{recordId}",
        tag = "classbook",
        security(("bearerAuth" = [])),
        request_body(
            content = SaveRecordRequest,
            content_type = "application/json"
        ),
        params(
            (
                "recordId" = String,
                description = "record Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = ()
            )
        )
    )
    ]
    fn post_edit_classbook() {}

    #[utoipa::path(
        get,
        path = "/lesson/{lessonId}/past",
        tag = "classbook",
        security(("bearerAuth" = [])),
        params(
            (
                "lessonId" = String,
                description = "Lesson Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = LessonPast
            )
        )
    )
    ]
    fn get_previous_lesson_info() {}

    #[utoipa::path(
        get,
        path = "/classbook/lessonTags",
        tag = "classbook",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<LessonTag>
            )
        )
    )
    ]
    fn get_lesson_tags() {}

    #[utoipa::path(
        get,
        path = "/lesson/{lessonId}/absence",
        tag = "classbook",
        security(("bearerAuth" = [])),
        params(
            (
                "lessonId" = String,
                description = "Lesson Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = AbsenceResponse
            )
        )
    )
    ]
    fn get_classbook_absence() {}

    #[utoipa::path(
        get,
        path = "/classbook",
        tag = "classbook",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Entries
            )
        )
    )
    ]
    fn get_classbook() {}

    #[utoipa::path(
        get,
        path = "/lesson/{lessonId}/studentsTimetable",
        tag = "classbook",
        security(("bearerAuth" = [])),
        params(
            (
                "lessonId" = String,
                description = "Lesson Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = StudentsTimetableResponse
            )
        )
    )
    ]
    fn get_classbook_student_timetable() {}

    #[utoipa::path(
        put,
        path = "/lesson/{lessonId}/absence",
        tag = "classbook",
        security(("bearerAuth" = [])),
        params(
            (
                "lessonId" = String,
                description = "Lesson Id"
            )
        ),
        request_body(
            content = Vec<SaveAbsenceRequest>,
            content_type = "application/json"
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = AbsenceRecordResult
            )
        )
    )
    ]
    fn put_classbook_absence() {}

    #[derive(OpenApi)]
    #[openapi(paths(
        post_edit_classbook,
        get_previous_lesson_info,
        get_lesson_tags,
        get_classbook_absence,
        get_classbook,
        get_classbook_student_timetable,
        put_classbook_absence
    ))]
    pub struct ClassbookApi;
}
