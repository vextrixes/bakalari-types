use crate::{endpoints::macros::new_endpoint, homeworks::Homeworks};
use std::marker::PhantomData;

new_endpoint!(
    GET_HOMEWORKS_COUNT_ENDPOINT,
    Get,
    "/api/3/homeworks/count-actual",
    true,
    i64
);

// ID = homework ID (String)
// finished = homework state (bool)
new_endpoint!(
    GET_HOMEWORK_DONE_ENDPOINT,
    Get,
    "/api/3/homeworks/{id}/student-done/{finished}",
    true,
    bool
);

// Query 'from' and 'to' (Datetime)
new_endpoint!(
    GET_HOMEWORKS_ENDPOINT,
    Get,
    "/api/3/homeworks",
    true,
    Homeworks
);

#[cfg(feature = "OpenAPI")]
#[allow(unused)]
pub mod openapi {
    use crate::homeworks::Homeworks;
    use utoipa::OpenApi;

    #[utoipa::path(
        get,
        path = "/count-actual",
        tag = "homeworks",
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
    fn get_homeworks_count() {}

    #[utoipa::path(
        get,
        path = "/{id}/student-done/{finished}",
        tag = "homeworks",
        security(("bearerAuth" = [])),
        params(
            (
                "id" = String,
                description = "Homework Id"
            ),
            (
                "finished" = bool,
                description = "Homework state"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = bool
            )
        )
    )
    ]
    fn get_homework_done() {}

    #[utoipa::path(
        get,
        path = "",
        tag = "homeworks",
        security(("bearerAuth" = [])),
        params(
            (
                "from" = String,
                Query,
                description = "Start date"
            ),
            (
                "to" = String,
                Query,
                description = "End date"
            )
        ),
        responses(
            (
                status = 200,
                description = "success",
                body = Homeworks
            )
        )
    )
    ]
    fn get_homeworks() {}

    #[derive(OpenApi)]
    #[openapi(paths(get_homeworks_count, get_homework_done, get_homeworks))]
    pub struct HomeworksApi;
}
