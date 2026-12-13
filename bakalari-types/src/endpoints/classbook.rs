use bakalari_types_macros::new_endpoint;

new_endpoint!(
    post_edit_classbook,
    Post,
    crate::endpoints::Url {
        path: "/api/3/classbook/{recordId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("recordId")]
    },
    true,
    Json,
    (),
    crate::classbook::SaveRecordRequest,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Classbook")]
    }
);

new_endpoint!(
    get_previous_lesson_info_classbook,
    Get,
    crate::endpoints::Url {
        path: "/api/3/lesson/{lessonId}/past",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("lessonId")]
    },
    true,
    crate::classbook::LessonPast,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Classbook")]
    }
);

new_endpoint!(
    get_lesson_tags_classbook,
    Get,
    crate::endpoints::Url::from_str("/api/3/classbook/lessonTags"),
    true,
    Vec<crate::classbook::LessonTag>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Classbook")]
    }
);

new_endpoint!(
    get_classbook_absence,
    Get,
    crate::endpoints::Url {
        path: "/api/3/lesson/{lessonId}/absence",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("lessonId")]
    },
    true,
    crate::classbook::AbsenceResponse,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Classbook")]
    }
);

new_endpoint!(
    get_classbook,
    Get,
    crate::endpoints::Url {
        path: "/api/3/classbook",
        query_params: &[
            crate::endpoints::Param::String("from"),
            crate::endpoints::Param::String("to")
        ],
        url_params: &[]
    },
    true,
    crate::classbook::Entries,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Classbook")]
    }
);

new_endpoint!(
    get_classbook_student_timetable,
    Get,
    crate::endpoints::Url {
        path: "/api/3/lesson/{lessonId}/studentsTimetable",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("lessonId")]
    },
    true,
    crate::classbook::StudentsTimetableResponse,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Classbook")]
    }
);

new_endpoint!(
    put_classbook_absence,
    Put,
    crate::endpoints::Url {
        path: "/api/3/lesson/{lessonId}/absence",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("lessonId")]
    },
    true,
    Json,
    crate::classbook::AbsenceRecordResult,
    Vec<crate::classbook::SaveAbsenceRequest>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Classbook")]
    }
);
