use crate::{endpoints::macros::new_endpoint, teaching::Teaching};
use std::marker::PhantomData;

new_endpoint!(
    GET_TEACHING_ENDPOINT,
    Get,
    "/api/3/subjects/themes/{subjectId}",
    true,
    Teaching
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::teaching::Teaching;
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "/themes/{subjectId}",
        tag = "teaching",
        security(("bearerAuth" = [])),
        params(
            (
                "subjectId" = String,
                description = "Subject Id"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = Teaching
            )
        )
    )
    ]
    fn get_teaching() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_teaching))]
    pub struct TeachingApi;
}
