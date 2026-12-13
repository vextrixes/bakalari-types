use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_events,
    Get,
    crate::endpoints::Url {
        path: "/api/3/events",
        query_params: &[
            crate::endpoints::Param::String("from"),
            crate::endpoints::Param::String("to")
        ],
        url_params: &[]
    },
    true,
    crate::events::Events,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Events")]
    }
);

new_endpoint!(
    get_my_events,
    Get,
    crate::endpoints::Url {
        path: "/api/3/events/my",
        query_params: &[
            crate::endpoints::Param::String("from"),
            crate::endpoints::Param::String("to")
        ],
        url_params: &[]
    },
    true,
    crate::events::Events,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "TODO",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Events")]
    }
);
