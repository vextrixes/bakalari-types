use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_homeworks_count,
    Get,
    crate::endpoints::Url::from_str("/api/3/homeworks/count-actual"),
    true,
    i64,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Gives the number of uncompleted homeworks",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Homework")]
    }
);

new_endpoint!(
    get_homework_done,
    Get,
    crate::endpoints::Url {
        path: "/api/3/homeworks/{id}/student-done/{finished}",
        query_params: &[],
        url_params: &[
            crate::endpoints::Param::String("id"),
            crate::endpoints::Param::Bool("finished")
        ]
    },
    true,
    bool,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Returns the homework completion status",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Homework")]
    }
);

new_endpoint!(
    get_homeworks,
    Get,
    crate::endpoints::Url {
        path: "/api/3/homeworks",
        query_params: &[
            crate::endpoints::Param::String("from"), //DateTime
            crate::endpoints::Param::String("to")    //DateTime
        ],
        url_params: &[]
    },
    true,
    crate::homeworks::Homeworks,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Homework")]
    }
);
