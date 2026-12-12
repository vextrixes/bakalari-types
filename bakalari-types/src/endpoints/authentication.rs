use bakalari_types_macros::new_endpoint;

new_endpoint!(
    post_login,
    Post,
    crate::endpoints::Url {
        path: "/api/login",
        query_params: &[]
    },
    false,
    Urlencoded,
    crate::authentication::LoginSuccess,
    crate::authentication::LoginRequest,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: Some("goon"),
        response_description: "goon",
        deprecated: None,
        extra_responses: &[],
        extras: &[]
    }
);

new_endpoint!(
    get_open_id_discovery,
    Get,
    crate::endpoints::Url {
        path: "/.well-known/openid-configuration",
        query_params: &[]
    },
    false,
    crate::authentication::OpenIdDiscovery,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: Some("goon"),
        response_description: "goon",
        deprecated: None,
        extra_responses: &[],
        extras: &[]
    }
);

new_endpoint!(
    get_login_token,
    Get,
    crate::endpoints::Url {
        path: "/api/3/logintoken",
        query_params: &[]
    },
    true,
    String,
    true,
    crate::endpoints::OpenAPIEndpointConfig {
        request_body_required: false,
        request_body_description: Some("goon"),
        response_description: "goon",
        deprecated: None,
        extra_responses: &[],
        extras: &[]
    }
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::authentication::{LoginRequest, LoginSuccess, OpenIdDiscovery};
    use utoipa::OpenApi;

    #[utoipa::path(
        post,
        path = "api/login",
        tag = "auth",
        request_body(
            content = LoginRequest,
            content_type = "application/x-www-form-urlencoded"
        ),
        responses(
            (
                status = 200,
                description = "success",
                content_type = "application/json",
                body = LoginSuccess
            )
        )
    )
    ]
    fn post_login_path() {}

    #[utoipa::path(
        get,
        path = ".well-known/openid-configuration",
        tag = "auth",
        responses(
            (
                status = 200,
                description = "success",
                content_type = "application/json",
                body = OpenIdDiscovery
            )
        )
    )
    ]
    fn get_open_id_discovery_path() {}

    #[utoipa::path(
        get,
        path = "api/3/logintoken",
        tag = "auth",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                content_type = "application/json",
                body = String
            )
        )
    )
    ]
    fn get_login_token_path() {}

    #[derive(OpenApi)]
    #[openapi(paths(post_login_path, get_open_id_discovery_path, get_login_token_path))]
    pub struct AuthApi;
}
