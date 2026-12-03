use crate::endpoints::macros::new_endpoint;

new_endpoint!(
    post_edit_classbook,
    Post,
    "/api/3/classbook/{recordId}",
    true,
    (),
    crate::classbook::SaveRecordRequest
);

new_endpoint!(
    get_previous_lesson_info_classbook,
    Get,
    "/api/3/lesson/{lessonId}/past",
    true,
    crate::classbook::LessonPast
);

new_endpoint!(
    get_lesson_tags_classbook,
    Get,
    "/api/3/classbook/lessonTags",
    true,
    Vec<crate::classbook::LessonTag>
);

new_endpoint!(
    get_classbook_absence,
    Get,
    "/api/3/lesson/{lessonId}/absence",
    true,
    crate::classbook::AbsenceResponse
);

new_endpoint!(
    get_classbook,
    Get,
    "/api/3/classbook",
    true,
    crate::classbook::Entries
);

new_endpoint!(
    get_classbook_student_timetable,
    Get,
    "/api/3/lesson/{lessonId}/studentsTimetable",
    true,
    crate::classbook::StudentsTimetableResponse
);

new_endpoint!(
    put_classbook_absence,
    Put,
    "/api/3/lesson/{lessonId}/absence",
    true,
    crate::classbook::AbsenceRecordResult,
    Vec<crate::classbook::SaveAbsenceRequest>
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
