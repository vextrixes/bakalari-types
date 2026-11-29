use crate::{endpoints::macros::new_endpoint, web_modules::WebModulesResponse};
use std::marker::PhantomData;

new_endpoint!(
    GET_WEBMODULES_ENDPOINT,
    Get,
    "/api/3/webmodule",
    true,
    WebModulesResponse
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::web_modules::WebModulesResponse;
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "/webmodule",
        tag = "web_modules",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = WebModulesResponse
            )
        )
    )
    ]
    fn get_web_modules() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_web_modules))]
    pub struct WebModulesApi;
}
