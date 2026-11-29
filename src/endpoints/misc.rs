use crate::{endpoints::macros::new_endpoint, misc::ApiInfo};
use std::marker::PhantomData;

new_endpoint!(GET_API_V3_INFO_ENDPOINT, Get, "/api/3", false, ApiInfo);

new_endpoint!(GET_APIS_INFO_ENDPOINT, Get, "/api", false, Vec<ApiInfo>);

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
