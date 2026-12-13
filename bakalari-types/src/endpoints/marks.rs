use bakalari_types_macros::new_endpoint;

new_endpoint!(
    post_confirm_marks,
    Post,
    crate::endpoints::Url::from_str("/api/3/marks/SetClassificationConfirmation"),
    true,
    Json,
    (),
    Vec<String>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: true,
        request_body_description: Some("TODO"),
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marks")]
    }
);

new_endpoint!(
    get_count_new_marks,
    Get,
    crate::endpoints::Url {
        path: "/api/3/marks/count-new",
        query_params: &[crate::endpoints::Param::String("lastCheckDate")],
        url_params: &[]
    },
    true,
    i64,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Gives the number of new marks",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marks")]
    }
);

new_endpoint!(
    get_marks,
    Get,
    crate::endpoints::Url {
        path: "/api/3/marks",
        query_params: &[
            crate::endpoints::Param::String("lastCheckDate"),
            crate::endpoints::Param::String("from"),
            crate::endpoints::Param::String("to")
        ],
        url_params: &[]
    },
    true,
    crate::marks::Marks,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Marks")]
    }
);
