use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_subjects,
    Get,
    crate::endpoints::Url::from_str("/api/3/subjects"),
    true,
    crate::subjects::Subjects,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Lists the user's subjects",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Subjects")]
    }
);
