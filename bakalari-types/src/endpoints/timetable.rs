use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_permament_timetable,
    Get,
    crate::endpoints::Url::from_str("/api/3/timetable/permanent"),
    true,
    crate::timetable::Timetable,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Gives the permanent timetable",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Timetable")]
    }
);

new_endpoint!(
    get_permament_timetable_class,
    Get,
    crate::endpoints::Url {
        path: "/api/3/timetable/permanent/class/{classId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("classId")]
    },
    true,
    crate::timetable::Timetable,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Gives the permanent timetable for a class",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Timetable")]
    }
);

new_endpoint!(
    get_week_timetable,
    Get,
    crate::endpoints::Url {
        path: "/api/3/timetable/actual",
        query_params: &[crate::endpoints::Param::String("date")],
        url_params: &[]
    },
    true,
    crate::timetable::Timetable,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Gives the current timetable",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Timetable")]
    }
);

new_endpoint!(
    get_week_timetable_class,
    Get,
    crate::endpoints::Url {
        path: "/api/3/timetable/actual/class/{classId}",
        query_params: &[crate::endpoints::Param::String("date")],
        url_params: &[crate::endpoints::Param::String("classId")]
    },
    true,
    crate::timetable::Timetable,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Gives the current timetable for a class",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Timetable")]
    }
);

//TODO: endpoint /api/3/timetable/student/:studentId?toDate=str&fromDate=str
