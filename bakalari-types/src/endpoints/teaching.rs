use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_teaching,
    Get,
    crate::endpoints::Url {
        path: "/api/3/subjects/themes/{subjectId}",
        query_params: &[],
        url_params: &[crate::endpoints::Param::String("subjectId")]
    },
    true,
    crate::teaching::Teaching,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Gives the themes for a subject",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Teaching")]
    }
);
