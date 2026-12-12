use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_can_student_excuse_absence,
    Get,
    crate::endpoints::Url {
        path: "/api/3/absence/canexcuse/{studentId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("studentId")]
    },
    true,
    bool,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Absence")]
    }
);

new_endpoint!(
    get_student_absence,
    Get,
    crate::endpoints::Url::from_str("/api/3/absence/student"),
    true,
    crate::absence::AbsenceOverviewResponse,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Absence")]
    }
);

new_endpoint!(
    get_student_timetable_with_absences,
    Get,
    crate::endpoints::Url {
        path: "/api/3/timetable/student/{studentId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("studentId")]
    },
    true,
    crate::absence::StudentTimetableAbsenceResponse,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Absence")]
    }
);

new_endpoint!(
    put_excuse_komens_absence,
    Put,
    crate::endpoints::Url {
        path: "/api/3/timetable/student/{studentId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("studentId")]
    },
    true,
    Json,
    crate::absence::ExcuseAbsenceResponse,
    (), //TODO unknown behaviour (and request type) // probably absenceRecord or AbsenceRecordWithSubject
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: Some("Unknown request type (TODO)"),
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Absence")]
    }
);
