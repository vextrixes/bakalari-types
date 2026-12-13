use bakalari_types_macros::new_endpoint;

new_endpoint!(
    post_login,
    Post,
    crate::endpoints::Url::from_str("/api/login"),
    false,
    Urlencoded,
    crate::authentication::LoginSuccess,
    crate::authentication::LoginRequest,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: Some("User login details"),
        response_description: "Returns an API token",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Auth")]
    }
);

new_endpoint!(
    get_open_id_discovery,
    Get,
    crate::endpoints::Url::from_str("/.well-known/openid-configuration"),
    false,
    crate::authentication::OpenIdDiscovery,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Open id configuration",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("open ID")]
    }
);

new_endpoint!(
    get_login_token,
    Get,
    crate::endpoints::Url {
        path: "/api/3/logintoken",
        query_params: &[crate::endpoints::Param::String("returnUrl")],
        url_params: &[]
    },
    true,
    String,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: None,
        response_description: "Returns a token to be used with a web module",
        deprecated: None,
        extra_responses: &[],
        extras: &[crate::endpoints::OpenAPIExtra::Tag("Auth")]
    }
);
