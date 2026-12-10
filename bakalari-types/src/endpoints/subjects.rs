use bakalari_types_macros::new_endpoint;

new_endpoint!(
    get_subjects,
    Get,
    "/api/3/subjects",
    true,
    crate::subjects::Subjects,
    true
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
