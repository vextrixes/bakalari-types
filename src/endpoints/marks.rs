use crate::endpoints::macros::new_endpoint;

new_endpoint!(
    post_confirm_marks,
    Post,
    "/api/3/marks/SetClassificationConfirmation",
    true,
    crate::endpoints::ContentType::Json,
    (),
    Vec<String>
);

new_endpoint!(
    get_count_new_marks,
    Get,
    "/api/3/marks/count-new",
    true,
    i64
);

new_endpoint!(
    get_marks,
    Get,
    "/api/3/marks",
    true,
    crate::marks::Marks
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::marks::Marks;
    use utoipa::OpenApi;

    #[utoipa::path(
        post,
        path = "/SetClassificationConfirmation",
        tag = "marks",
        security(("bearerAuth" = [])),
        request_body(
            content = Vec<String>,
            content_type = "application/json"
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = ()
            )
        )
    )
    ]
    fn post_confirm_marks() {}

    #[utoipa::path(
        get,
        path = "/count-new",
        tag = "marks",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = i64
            )
        )
    )
    ]
    fn get_count_new_marks() {}

    #[utoipa::path(
        get,
        path = "",
        tag = "marks",
        security(("bearerAuth" = [])),
        responses(
            (
                status = 200,
                description = "success",
                body = Marks
            )
        )
    )
    ]
    fn get_marks() {}

    #[derive(OpenApi)]
    #[openapi(paths(post_confirm_marks, get_count_new_marks, get_marks))]
    pub struct MarksApi;
}
