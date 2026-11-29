use crate::{
    authentication::{LoginRequest, LoginSuccess, OpenIdDiscovery},
    endpoints::{ContentType, macros::new_endpoint},
};
use std::marker::PhantomData;

new_endpoint!(
    POST_LOGIN_ENDPOINT,
    Post,
    "/api/login",
    false,
    ContentType::Urlencoded,
    LoginSuccess,
    LoginRequest
);

new_endpoint!(
    GET_OPEN_ID_DISCOVERY_ENDPOINT,
    Get,
    "/.well-known/openid-configuration",
    false,
    OpenIdDiscovery
);

new_endpoint!(
    GET_LOGIN_TOKEN_ENDPOINT,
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
        path = ".api/3/logintoken",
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
