use crate::{endpoints::macros::new_endpoint, subjects::Subjects};
use std::marker::PhantomData;

new_endpoint!(
    GET_SUBJECTS_ENDPOINT,
    Get,
    "/api/3/subjects",
    true,
    Subjects
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::subjects::Subjects;
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "",
        tag = "subjects",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Subjects
            )
        )
    )
    ]
    fn get_subjects() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_subjects))]
    pub struct SubjectsApi;
}
