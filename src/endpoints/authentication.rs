use crate::endpoints::macros::new_endpoint;

new_endpoint!(
    post_login,
    Post,
    "/api/login",
    false,
    crate::endpoints::ContentType::Urlencoded,
    crate::authentication::LoginSuccess,
    crate::authentication::LoginRequest
);

new_endpoint!(
    get_open_id_discovery,
    Get,
    "/.well-known/openid-configuration",
    false,
    crate::authentication::OpenIdDiscovery
);

new_endpoint!(
    get_login_token,
    Get,
    "/api/3/logintoken",
    true,
    String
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
