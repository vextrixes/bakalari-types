use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_events,
    Get,
    crate::endpoints::Url::from_str("/api/3/events"),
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
    crate::endpoints::Url::from_str("/api/3/events/my"),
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
