use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_webmodules,
    Get,
    crate::endpoints::Url::from_str("/api/3/webmodule"),
    true,
    crate::web_modules::WebModulesResponse,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Returns web modules enabled by the server",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Web modules")]
    }
);
