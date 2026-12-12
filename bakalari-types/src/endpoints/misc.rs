use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_api_v3_info,
    Get,
    crate::endpoints::Url::from_str("/api/3"),
    false,
    crate::misc::ApiInfo,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Returns the API v3 version",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("API info")]
    }
);

new_endpoint!(
    get_apis_info,
    Get,
    crate::endpoints::Url::from_str("/api"),
    false,
    Vec<crate::misc::ApiInfo>,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Lists all supported API versions by the server",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("API info")]
    }
);
