use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_webmodules,
    Get,
    "/api/3/webmodule",
    true,
    crate::web_modules::WebModulesResponse,
    true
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
