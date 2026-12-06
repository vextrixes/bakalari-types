use crate::endpoints::macros::new_endpoint;

new_endpoint!(
    get_api_v3_info,
    Get,
    "/api/3",
    false,
    crate::misc::ApiInfo
);

new_endpoint!(
    get_apis_info,
    Get,
    "/api",
    false,
    Vec<crate::misc::ApiInfo>
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::misc::ApiInfo;
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "api/3",
        tag = "misc",
        responses(
            (
                status = 200,
                description = "success",
                body = ApiInfo
            )
        )
    )
    ]
    fn get_api_v3_info() {}

    #[utoipa::path(
        get,
        path = "api",
        tag = "misc",
        responses(
            (
                status = 200,
                description = "success",
                body = Vec<ApiInfo>
            )
        )
    )
    ]
    fn get_apis_info() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_api_v3_info, get_apis_info))]
    pub struct MiscApi;
}
